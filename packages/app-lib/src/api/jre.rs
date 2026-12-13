//! Authentication flow interface
use crate::event::emit::{emit_loading, emit_warning, init_loading};
use crate::install::{
    InstallErrorContext, InstallJavaStep, InstallPhaseDetails, InstallPhaseId,
    InstallProgress, InstallProgressReporter,
};
use crate::state::JavaVersion;
use crate::util::fetch::{
    FetchProgressFn, fetch_advanced, fetch_advanced_with_progress, fetch_json,
};
use dashmap::DashMap;
use reqwest::Method;
use serde::Deserialize;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::LazyLock;
use sysinfo::{MemoryRefreshKind, RefreshKind};
use tokio_util::sync::CancellationToken;

use crate::util::io;
use crate::util::jre::extract_java_version;
use crate::{
    ErrorKind, LoadingBarType, State,
    util::jre::{self},
};
use anyhow::{Context, bail};

pub async fn get_java_versions() -> crate::Result<DashMap<u32, JavaVersion>> {
    let state = State::get().await?;

    JavaVersion::get_all(&state.pool).await
}

pub async fn set_java_version(java_version: JavaVersion) -> crate::Result<()> {
    let state = State::get().await?;
    let _runtime_lease = state.content_store.runtime_cache_lock.read().await;
    java_version.upsert(&state.pool).await?;
    Ok(())
}

// Searches for jres on the system given a java version (ex: 1.8, 1.17, 1.18)
// Allow higher allows for versions higher than the given version to be returned ('at least')
pub async fn find_filtered_jres(
    java_version: Option<u32>,
) -> crate::Result<Vec<JavaVersion>> {
    let state = State::get().await?;
    let jres = jre::get_all_jre(&state.directories.java_versions_dir()).await?;

    // Filter out JREs that are not 1.17 or higher
    Ok(if let Some(java_version) = java_version {
        jres.into_iter()
            .filter(|jre| {
                let jre_version = extract_java_version(&jre.version);
                if let Ok(jre_version) = jre_version {
                    jre_version == java_version
                } else {
                    false
                }
            })
            .collect()
    } else {
        jres
    })
}

pub async fn auto_install_java(java_version: u32) -> crate::Result<PathBuf> {
    auto_install_java_with_loading(java_version, true).await
}

pub async fn auto_install_java_with_loading(
    java_version: u32,
    show_loading: bool,
) -> crate::Result<PathBuf> {
    auto_install_java_inner(java_version, show_loading, None).await
}

pub async fn auto_install_java_with_reporter(
    java_version: u32,
    reporter: InstallProgressReporter,
) -> crate::Result<PathBuf> {
    auto_install_java_inner(java_version, false, Some(reporter)).await
}

const JAVA_INSTALL_STEPS: u64 = 4;
const JAVA_DOWNLOAD_PROGRESS_MIN_BYTES: u64 = 256 * 1024;

async fn update_java_install_progress(
    reporter: Option<&InstallProgressReporter>,
    java_version: u32,
    step: InstallJavaStep,
    progress: Option<InstallProgress>,
) -> crate::Result<()> {
    if let Some(reporter) = reporter {
        reporter
            .update(
                InstallPhaseId::PreparingJava,
                progress,
                InstallPhaseDetails::Java {
                    major_version: java_version,
                    step,
                },
            )
            .await?;
    }

    Ok(())
}

fn java_step_progress(current: u64) -> InstallProgress {
    InstallProgress {
        current,
        total: JAVA_INSTALL_STEPS,
        secondary: None,
    }
}

/// Официальные сборки OpenJDK: если CDN одного вендора недоступен, пробуем следующий.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JavaDownloadSource {
    Adoptium,
    Zulu,
    Microsoft,
}

impl JavaDownloadSource {
    fn label(self) -> &'static str {
        match self {
            Self::Adoptium => "Eclipse Temurin (GitHub)",
            Self::Zulu => "Azul Zulu",
            Self::Microsoft => "Microsoft OpenJDK",
        }
    }
}

/// Выбранный в настройках источник — предпочтение: если он недоступен или не
/// выпускает нужную версию (Microsoft без Java 8), пробуем остальные.
fn java_download_order(preference: &str) -> Vec<JavaDownloadSource> {
    const ALL: [JavaDownloadSource; 3] = [
        JavaDownloadSource::Adoptium,
        JavaDownloadSource::Zulu,
        JavaDownloadSource::Microsoft,
    ];

    let preferred = match preference {
        "zulu" => JavaDownloadSource::Zulu,
        "microsoft" => JavaDownloadSource::Microsoft,
        "adoptium" => JavaDownloadSource::Adoptium,
        _ => return ALL.to_vec(),
    };

    let mut order = vec![preferred];
    order.extend(ALL.into_iter().filter(|source| *source != preferred));
    order
}

/// Если предпочтительный источник не подошёл, показываем уведомление о том,
/// что скачивание пойдёт с другого источника.
async fn warn_source_fallback(
    index: usize,
    sources: &[JavaDownloadSource],
    reason: &str,
) -> crate::Result<()> {
    if index != 0 {
        return Ok(());
    }

    let message = match sources.get(index + 1) {
        Some(next) => format!("{reason}. Switching to {}.", next.label()),
        None => {
            format!("{reason}. No other Java download source is available.")
        }
    };

    emit_warning(&message).await
}

static JAVA_INSTALL_CANCELS: LazyLock<DashMap<u32, CancellationToken>> =
    LazyLock::new(DashMap::new);

type JavaInstallResult = Result<PathBuf, String>;
static JAVA_INSTALL_RESULTS: LazyLock<
    DashMap<u32, tokio::sync::watch::Sender<Option<JavaInstallResult>>>,
> = LazyLock::new(DashMap::new);

struct JavaInstallGuard(u32);

impl Drop for JavaInstallGuard {
    fn drop(&mut self) {
        JAVA_INSTALL_CANCELS.remove(&self.0);
        JAVA_INSTALL_RESULTS.remove(&self.0);
    }
}

pub fn cancel_java_install(java_version: u32) -> bool {
    match JAVA_INSTALL_CANCELS.get(&java_version) {
        Some(cancel) => {
            cancel.cancel();
            true
        }
        None => false,
    }
}

fn java_install_canceled() -> crate::Error {
    ErrorKind::InputError("java install canceled".to_string()).into()
}

/// Обёртка над шагом установки: прерывается по кнопке отмены и по отмене
/// задания установки.
async fn cancellable_java_step<T: Send>(
    cancel: &CancellationToken,
    step: impl Future<Output = crate::Result<T>>,
) -> crate::Result<T> {
    tokio::select! {
        biased;
        () = cancel.cancelled() => Err(java_install_canceled()),
        result = crate::install::control::download_step(step) => result?,
    }
}

struct JavaPackage {
    download_url: String,
    name: String,
}

#[derive(Deserialize)]
struct ZuluPackage {
    download_url: String,
    name: String,
}

#[derive(Deserialize)]
struct AdoptiumRelease {
    binary: AdoptiumBinary,
}

#[derive(Deserialize)]
struct AdoptiumBinary {
    package: Option<AdoptiumPackage>,
}

#[derive(Deserialize)]
struct AdoptiumPackage {
    link: String,
    name: String,
}

#[derive(Deserialize)]
struct GithubRelease {
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

fn adoptium_target() -> Option<(&'static str, &'static str)> {
    let os = match std::env::consts::OS {
        "windows" => "windows",
        "linux" => "linux",
        "macos" => "mac",
        _ => return None,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "aarch64",
        "x86" => "x86",
        _ => return None,
    };
    Some((os, arch))
}

fn microsoft_package(java_version: u32) -> Option<JavaPackage> {
    if java_version < 11 {
        return None;
    }
    let (os, arch, ext) = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => ("windows", "x64", "zip"),
        ("windows", "aarch64") => ("windows", "aarch64", "zip"),
        ("linux", "x86_64") => ("linux", "x64", "tar.gz"),
        ("linux", "aarch64") => ("linux", "aarch64", "tar.gz"),
        ("macos", "x86_64") => ("macos", "x64", "tar.gz"),
        ("macos", "aarch64") => ("macos", "aarch64", "tar.gz"),
        _ => return None,
    };
    let name = format!("microsoft-jdk-{java_version}-{os}-{arch}.{ext}");
    Some(JavaPackage {
        download_url: format!("https://aka.ms/download-jdk/{name}"),
        name,
    })
}

async fn resolve_adoptium_github(
    state: &State,
    java_version: u32,
    os: &str,
    arch: &str,
) -> crate::Result<Option<JavaPackage>> {
    let release_url = format!(
        "https://api.github.com/repos/adoptium/temurin{java_version}-binaries/releases/latest"
    );
    let release = fetch_json::<GithubRelease>(
        Method::GET,
        &release_url,
        None,
        None,
        None,
        &state.fetch_semaphore,
        &state.pool,
    )
    .await?;

    let marker = format!("jre_{arch}_{os}_hotspot_");
    let extension = if os == "windows" { ".zip" } else { ".tar.gz" };
    Ok(release
        .assets
        .into_iter()
        .find(|asset| {
            asset.name.contains(&marker) && asset.name.ends_with(extension)
        })
        .map(|asset| JavaPackage {
            download_url: asset.browser_download_url,
            name: asset.name,
        }))
}

async fn resolve_java_package(
    state: &State,
    java_version: u32,
    source: JavaDownloadSource,
) -> crate::Result<Option<JavaPackage>> {
    match source {
        JavaDownloadSource::Zulu => {
            let metadata_url = format!(
                "https://api.azul.com/metadata/v1/zulu/packages?arch={}&java_version={}&os={}&archive_type=zip&javafx_bundled=false&java_package_type=jre&page_size=1",
                std::env::consts::ARCH,
                java_version,
                std::env::consts::OS
            );
            let packages = fetch_json::<Vec<ZuluPackage>>(
                Method::GET,
                &metadata_url,
                None,
                None,
                None,
                &state.fetch_semaphore,
                &state.pool,
            )
            .await?;
            Ok(packages.into_iter().next().map(|package| JavaPackage {
                download_url: package.download_url,
                name: package.name,
            }))
        }
        JavaDownloadSource::Adoptium => {
            let Some((os, arch)) = adoptium_target() else {
                return Ok(None);
            };

            // GitHub отдаётся из РФ без VPN, а api.adoptium.net на Cloudflare — нет.
            match resolve_adoptium_github(state, java_version, os, arch).await {
                Ok(Some(package)) => return Ok(Some(package)),
                Ok(None) => {
                    tracing::warn!("Temurin GitHub releases have no JRE asset")
                }
                Err(err) => {
                    tracing::warn!(
                        "Temurin GitHub releases lookup failed: {err}"
                    );
                }
            }

            let metadata_url = format!(
                "https://api.adoptium.net/v3/assets/latest/{java_version}/hotspot?architecture={arch}&image_type=jre&os={os}&vendor=eclipse"
            );
            let releases = fetch_json::<Vec<AdoptiumRelease>>(
                Method::GET,
                &metadata_url,
                None,
                None,
                None,
                &state.fetch_semaphore,
                &state.pool,
            )
            .await?;
            Ok(releases
                .into_iter()
                .find_map(|release| release.binary.package)
                .map(|package| JavaPackage {
                    download_url: package.link,
                    name: package.name,
                }))
        }
        JavaDownloadSource::Microsoft => Ok(microsoft_package(java_version)),
    }
}

fn java_archive_top_dir(name: &str) -> crate::Result<String> {
    let dir = name.split(['/', '\\']).next().unwrap_or_default();
    if dir.is_empty()
        || dir == "."
        || dir == ".."
        || dir.contains(':')
        || !matches!(
            std::path::Path::new(dir).components().next(),
            Some(std::path::Component::Normal(_))
        )
    {
        bail!(ErrorKind::InputError(
            "invalid Java archive directory".to_string()
        ));
    }
    Ok(dir.to_string())
}

fn tar_gz_top_dir(bytes: &[u8]) -> crate::Result<String> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(
        std::io::Cursor::new(bytes),
    ));
    for entry in archive.entries()? {
        let entry = entry?;
        let path = entry.path()?;
        if let Some(std::path::Component::Normal(name)) =
            path.components().next()
        {
            return java_archive_top_dir(&name.to_string_lossy());
        }
    }
    bail!(ErrorKind::InputError("empty Java archive".to_string()));
}

async fn auto_install_java_inner(
    java_version: u32,
    show_loading: bool,
    reporter: Option<InstallProgressReporter>,
) -> crate::Result<PathBuf> {
    let sender = match JAVA_INSTALL_RESULTS.entry(java_version) {
        dashmap::mapref::entry::Entry::Occupied(entry) => {
            let mut receiver = entry.get().subscribe();
            drop(entry);
            loop {
                let result = receiver.borrow_and_update().clone();
                if let Some(result) = result {
                    return result.map_err(|message| {
                        ErrorKind::InputError(message).into()
                    });
                }
                if receiver.changed().await.is_err() {
                    return Err(java_install_canceled());
                }
            }
        }
        dashmap::mapref::entry::Entry::Vacant(entry) => {
            let (sender, _) = tokio::sync::watch::channel(None);
            entry.insert(sender.clone());
            sender
        }
    };
    let _guard = JavaInstallGuard(java_version);
    let cancel = CancellationToken::new();
    JAVA_INSTALL_CANCELS.insert(java_version, cancel.clone());
    let result = auto_install_java_inner_impl(
        java_version,
        show_loading,
        reporter,
        &cancel,
    )
    .await;
    sender.send_replace(Some(
        result
            .as_ref()
            .map(Clone::clone)
            .map_err(ToString::to_string),
    ));
    result
}

async fn auto_install_java_inner_impl(
    java_version: u32,
    show_loading: bool,
    reporter: Option<InstallProgressReporter>,
    cancel: &CancellationToken,
) -> crate::Result<PathBuf> {
    let state = State::get().await?;
    let _runtime_lease = state.content_store.runtime_cache_lock.read().await;

    let loading_bar = if show_loading || reporter.is_some() {
        Some(
            init_loading(
                LoadingBarType::JavaDownload {
                    version: java_version,
                },
                100.0,
                "Downloading java version",
            )
            .await?,
        )
    } else {
        None
    };

    if let Some(loading_bar) = &loading_bar {
        emit_loading(
            loading_bar,
            0.0,
            Some(&format!("Looking for a Java {java_version} package")),
        )?;
    }
    update_java_install_progress(
        reporter.as_ref(),
        java_version,
        InstallJavaStep::FetchingMetadata,
        Some(java_step_progress(1)),
    )
    .await?;

    let preference = crate::state::Settings::get(&state.pool)
        .await?
        .modlex_java_download_source;
    let sources = java_download_order(&preference);
    let mut selected = None;
    let mut source_errors = Vec::new();

    for (index, source) in sources.iter().copied().enumerate() {
        if let Some(reporter) = &reporter {
            reporter
                .set_context(
                    InstallErrorContext::new(format!(
                        "fetch Java package metadata ({})",
                        source.label()
                    ))
                    .java_version(java_version)
                    .os(std::env::consts::OS)
                    .arch(std::env::consts::ARCH)
                    .build(),
                )
                .await?;
        }

        let package = match cancellable_java_step(
            cancel,
            resolve_java_package(&state, java_version, source),
        )
        .await
        {
            Ok(Some(package)) => package,
            Ok(None) => {
                source_errors
                    .push(format!("{}: no suitable package", source.label()));
                warn_source_fallback(
                    index,
                    &sources,
                    &format!(
                        "{} has no Java {java_version} build",
                        source.label()
                    ),
                )
                .await?;
                continue;
            }
            Err(err) => {
                if cancel.is_cancelled() {
                    return Err(err);
                }
                source_errors.push(format!("{}: {err}", source.label()));
                warn_source_fallback(
                    index,
                    &sources,
                    &format!("{} is unavailable", source.label()),
                )
                .await?;
                continue;
            }
        };

        if let Some(loading_bar) = &loading_bar {
            emit_loading(
                loading_bar,
                0.0,
                Some(&format!("Downloading from {}", source.label())),
            )?;
        }

        if let Some(reporter) = &reporter {
            reporter
                .set_context(
                    InstallErrorContext::new(format!(
                        "download Java archive ({})",
                        source.label()
                    ))
                    .urls(vec![package.download_url.clone()])
                    .file_path(package.name.clone())
                    .java_version(java_version)
                    .os(std::env::consts::OS)
                    .arch(std::env::consts::ARCH)
                    .build(),
                )
                .await?;
        }
        update_java_install_progress(
            reporter.as_ref(),
            java_version,
            InstallJavaStep::Downloading,
            None,
        )
        .await?;

        let file = cancellable_java_step(cancel, async {
            if reporter.is_some() {
                let mut last_reported_bytes = 0_u64;
                let download_reporter = reporter.clone();
                let mut progress = move |current: u64,
                                         total: u64|
                      -> Pin<
                    Box<dyn Future<Output = crate::Result<()>> + Send>,
                > {
                    let min_delta =
                        (total / 200).max(JAVA_DOWNLOAD_PROGRESS_MIN_BYTES);
                    if current < total
                        && current.saturating_sub(last_reported_bytes)
                            < min_delta
                    {
                        return Box::pin(async { Ok(()) });
                    }

                    last_reported_bytes = current;
                    let reporter = download_reporter.clone();
                    Box::pin(async move {
                        update_java_install_progress(
                            reporter.as_ref(),
                            java_version,
                            InstallJavaStep::Downloading,
                            Some(InstallProgress {
                                current,
                                total,
                                secondary: None,
                            }),
                        )
                        .await
                    })
                };

                fetch_advanced_with_progress(
                    Method::GET,
                    &package.download_url,
                    None,
                    None,
                    None,
                    None,
                    loading_bar.as_ref().map(|loading_bar| (loading_bar, 80.0)),
                    None,
                    &state.fetch_semaphore,
                    &state.pool,
                    Some(&mut progress as &mut FetchProgressFn<'_>),
                )
                .await
            } else {
                fetch_advanced(
                    Method::GET,
                    &package.download_url,
                    None,
                    None,
                    None,
                    None,
                    loading_bar.as_ref().map(|loading_bar| (loading_bar, 80.0)),
                    None,
                    &state.fetch_semaphore,
                    &state.pool,
                )
                .await
            }
        })
        .await;

        match file {
            Ok(bytes) => {
                if let Some(loading_bar) = &loading_bar {
                    emit_loading(
                        loading_bar,
                        10.0,
                        Some("Download complete, extracting Java"),
                    )?;
                }
                selected = Some((package, bytes));
                break;
            }
            Err(err) => {
                if cancel.is_cancelled() {
                    return Err(err);
                }
                tracing::warn!(
                    "Java download from {} failed: {err}",
                    source.label()
                );
                source_errors.push(format!("{}: {err}", source.label()));
            }
        }
    }

    let Some((download, file)) = selected else {
        bail!(ErrorKind::LauncherError(format!(
            "no Java Version found for Java version {}, OS {}, and Architecture {} (tried: {})",
            java_version,
            std::env::consts::OS,
            std::env::consts::ARCH,
            source_errors.join("; ")
        )));
    };

    let path = state.directories.java_versions_dir();

    if let Some(reporter) = &reporter {
        reporter
            .set_context(
                InstallErrorContext::new("read Java archive")
                    .urls(vec![download.download_url.clone()])
                    .file_path(download.name.clone())
                    .target_path(path.display().to_string())
                    .java_version(java_version)
                    .os(std::env::consts::OS)
                    .arch(std::env::consts::ARCH)
                    .build(),
            )
            .await?;
    }

    if let Some(loading_bar) = &loading_bar {
        emit_loading(loading_bar, 0.0, Some("Extracting java"))?;
    }
    update_java_install_progress(
        reporter.as_ref(),
        java_version,
        InstallJavaStep::Extracting,
        Some(java_step_progress(3)),
    )
    .await?;
    if let Some(reporter) = &reporter {
        reporter
            .set_context(
                InstallErrorContext::new("extract Java archive")
                    .urls(vec![download.download_url.clone()])
                    .file_path(download.name.clone())
                    .target_path(path.display().to_string())
                    .java_version(java_version)
                    .os(std::env::consts::OS)
                    .arch(std::env::consts::ARCH)
                    .build(),
            )
            .await?;
    }

    let top_dir = if file.starts_with(b"PK") {
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(file))
            .context(ErrorKind::InputError(
                "failed to read java zip".to_string(),
            ))?;
        let names = archive.file_names().collect::<Result<Vec<_>, _>>()?;
        let top_dir = names
            .first()
            .map(|name| java_archive_top_dir(name))
            .transpose()?
            .ok_or_else(|| {
                ErrorKind::InputError("empty Java archive".to_string())
            })?;

        let old_path = path.join(&top_dir);
        if old_path.exists() {
            io::remove_dir_all(old_path).await?;
        }

        archive.extract(&path).context(ErrorKind::InputError(
            "failed to extract java zip".to_string(),
        ))?;
        top_dir
    } else if file.starts_with(&[0x1f, 0x8b]) {
        let top_dir = tar_gz_top_dir(&file)?;

        let old_path = path.join(&top_dir);
        if old_path.exists() {
            io::remove_dir_all(old_path).await?;
        }

        tar::Archive::new(flate2::read::GzDecoder::new(std::io::Cursor::new(
            file,
        )))
        .unpack(&path)
        .context(ErrorKind::InputError(
            "failed to extract java archive".to_string(),
        ))?;
        top_dir
    } else {
        bail!(ErrorKind::InputError(
            "unknown Java archive format".to_string()
        ));
    };

    if let Some(loading_bar) = &loading_bar {
        emit_loading(loading_bar, 10.0, Some("Done extracting java"))?;
    }

    let mut base_path = path.join(top_dir);

    #[cfg(target_os = "macos")]
    {
        base_path = base_path
            .join("Contents")
            .join("Home")
            .join("bin")
            .join("java")
    }

    #[cfg(not(target_os = "macos"))]
    {
        base_path = base_path.join("bin").join(jre::JAVA_BIN)
    }

    let java = check_jre(base_path.clone()).await?;
    java.upsert(&state.pool).await?;
    Ok(base_path)
}

// Validates JRE at a given at a given path
pub async fn check_jre(path: PathBuf) -> crate::Result<JavaVersion> {
    jre::check_java_at_filepath(&path).await
}

// Test JRE at a given path
pub async fn test_jre(
    path: PathBuf,
    major_version: u32,
) -> crate::Result<bool> {
    let jre = match jre::check_java_at_filepath(&path).await {
        Ok(jre) => jre,
        Err(e) => {
            tracing::warn!("Invalid Java at {}: {e}", path.display());
            return Ok(false);
        }
    };
    let version = extract_java_version(&jre.version)?;
    tracing::info!(
        "Expected Java version {major_version}, and found {version} at {}",
        path.display()
    );
    Ok(version == major_version)
}

fn system_memory_bytes() -> u64 {
    sysinfo::System::new_with_specifics(
        RefreshKind::nothing()
            .with_memory(MemoryRefreshKind::nothing().with_ram()),
    )
    .total_memory()
}

/// Recommended default max heap (MiB) for new instances based on system RAM.
pub fn default_memory_max_mb() -> u32 {
    const BYTES_PER_GIB: u64 = 1024 * 1024 * 1024;
    let system_gib = system_memory_bytes() / BYTES_PER_GIB;

    if system_gib < 8 {
        1024 * 2
    } else if system_gib >= 24 {
        1024 * 6
    } else {
        1024 * 4
    }
}

// Gets maximum memory in KiB.
pub async fn get_max_memory() -> crate::Result<u64> {
    Ok(system_memory_bytes() / 1024)
}
