<script setup>
import { ModrinthApiError } from '@modrinth/api-client'
import {
	ArrowBigUpDashIcon,
	ArrowLeftRightIcon,
	CompassIcon,
	EyeOffIcon,
	ImageIcon,
	LogInIcon,
	LogOutIcon,
	PlayIcon,
	PlusIcon,
	RefreshCwIcon,
	ServerStackIcon,
	SettingsIcon,
	ShirtIcon,
	SpinnerIcon,
	// TagCategoryAudioIcon as AudioIcon,
	ToggleRightIcon,
	UserIcon,
	UserPlusIcon,
	XIcon,
} from '@modrinth/assets'
import {
	AccountSwitchOverlay,
	Admonition,
	Avatar,
	commonMessages,
	commonSettingsMessages,
	ContentInstallModal,
	ContentUpdaterModal,
	ContextMenu,
	CreationFlowModal,
	defineMessages,
	I18nDebugPanel,
	IconButton,
	LoadingBar,
	NotificationPanel,
	PopupNotificationPanel,
	provideFileDownload,
	provideLoadingState,
	provideModalBehavior,
	provideModrinthClient,
	provideNotificationManager,
	providePageContext,
	providePopupNotificationManager,
	TeleportOverflowMenu,
	TooltipDirective,
	useDebugLogger,
	useFormatBytes,
	useHostingIntercom,
	UserRoleIcon,
	useVIntl,
} from '@modrinth/ui'
import { renderString } from '@modrinth/utils/parse'
import { useQueries, useQuery, useQueryClient } from '@tanstack/vue-query'
import { getVersion } from '@tauri-apps/api/app'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { fetch as tauriFetch } from '@tauri-apps/plugin-http'
import { openUrl } from '@tauri-apps/plugin-opener'
import { type } from '@tauri-apps/plugin-os'
import { saveWindowState, StateFlags } from '@tauri-apps/plugin-window-state'
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterView, useRoute, useRouter } from 'vue-router'

import { useRouteLoading } from '@/app/runtime/use-route-loading'
import AppSidebar from '@/app/shell/sidebar/index.vue'
import AppTitleBar from '@/app/shell/title-bar/index.vue'
import { trackExternalFileDownload } from '@/components/ui/download-manager/external-file-downloads'
import ErrorModal from '@/components/ui/ErrorModal.vue'
import FloatingAccountWidget from '@/components/ui/FloatingAccountWidget.vue'
import GifCanvas from '@/components/ui/GifCanvas.vue'
import HostingUpdateRequired from '@/components/ui/HostingUpdateRequired.vue'
import HtmlWallpaper from '@/components/ui/HtmlWallpaper.vue'
import AddServerToInstanceModal from '@/components/ui/install_flow/AddServerToInstanceModal.vue'
import UnknownPackWarningModal from '@/components/ui/install_flow/UnknownPackWarningModal.vue'
import IconEditorModal from '@/components/ui/instance_settings/InstanceIconEditorModal.vue'
import MinecraftAuthErrorModal from '@/components/ui/minecraft-auth-error-modal/MinecraftAuthErrorModal.vue'
import MinecraftRequiredModal from '@/components/ui/minecraft-required-modal/MinecraftRequiredModal.vue'
import BetaChannelModal from '@/components/ui/modal/BetaChannelModal.vue'
import InstallToPlayModal from '@/components/ui/modal/InstallToPlayModal.vue'
import ModpackAlreadyInstalledModal from '@/components/ui/modal/ModpackAlreadyInstalledModal.vue'
import ModrinthAccountRequiredModal from '@/components/ui/modal/ModrinthAccountRequiredModal.vue'
import UpdateToPlayModal from '@/components/ui/modal/UpdateToPlayModal.vue'
import ModlexAiAgent from '@/components/ui/ModlexAiAgent.vue'
import NavButton from '@/components/ui/NavButton.vue'
import NewYearGreetingModal from '@/components/ui/new-year/NewYearGreetingModal.vue'
import NewYearSnow from '@/components/ui/new-year/NewYearSnow.vue'
import NewYearVignette from '@/components/ui/new-year/NewYearVignette.vue'
import QuickInstanceSwitcher from '@/components/ui/QuickInstanceSwitcher.vue'
import SharedInstanceInviteHandler from '@/components/ui/shared-instances/shared-instance-invite-handler/index.vue'
import SplashScreen from '@/components/ui/SplashScreen.vue'
import SurveyPopup from '@/components/ui/SurveyPopup.vue'
import { useCheckDisableMouseover } from '@/composables/macCssFix.js'
import { useAppEvent } from '@/composables/use-app-event'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useError } from '@/composables/use-error.js'
import { useInstanceMetadataRefresh } from '@/composables/use-instance-metadata-refresh'
import { useLauncherActivity } from '@/composables/use-launcher-activity'
import { useQuickInstanceLimit } from '@/composables/use-quick-instance-limit.ts'
import { isDarkTheme, useTheme } from '@/composables/use-theme.ts'
import { useVideoAudio } from '@/composables/use-video-audio'
import { useVideoPauseWatchdog } from '@/composables/use-video-pause-watchdog'
import { useVideoTrim } from '@/composables/use-video-trim'
import { config } from '@/config'
import { provideMinecraftAccounts } from '@/features/minecraft-accounts/context'
import AppSettingsModal from '@/features/settings/app-settings-modal/index.vue'
import { provideSettingsActions } from '@/features/settings/settings-actions'
import NewUpdateModal from '@/features/updates/new-update-modal/index.vue'
import { getAccountAppearance, rememberAccountAppearance } from '@/helpers/account-appearance.ts'
import { debugAnalytics, initAnalytics, trackEvent } from '@/helpers/analytics'
import { check_reachable } from '@/helpers/auth.js'
import { get_user, get_user_many, get_version } from '@/helpers/cache.js'
import { useFeatureFlag } from '@/helpers/feature-flags'
import { gameSettingsQueryOptions } from '@/helpers/game-options'
import { gifDecodingSupported } from '@/helpers/gif-frames'
import {
	globalBackgroundAnimated as modlexGlobalBackgroundAnimated,
	globalBackgroundBlurPx as modlexGlobalBackgroundBlurPx,
	globalBackgroundFreezeAt as modlexGlobalBackgroundFreezeAt,
	globalBackgroundIsGif as modlexGlobalBackgroundIsGif,
	globalBackgroundIsHtml as modlexGlobalBackgroundIsHtml,
	globalBackgroundIsVideo as modlexGlobalBackgroundIsVideo,
	globalBackgroundOpacity as modlexGlobalBackgroundOpacity,
	globalBackgroundPath as modlexGlobalBackgroundPath,
	globalBackgroundTrimEnd as modlexGlobalBackgroundTrimEnd,
	globalBackgroundTrimStart as modlexGlobalBackgroundTrimStart,
	globalBackgroundVolume as modlexGlobalBackgroundVolume,
	refreshGlobalBackground,
} from '@/helpers/global-background'
import { install_create_modpack_instance, install_get_modpack_preview } from '@/helpers/install'
import {
	apply_customization_icon,
	can_current_user_use_shared_instances,
	get as getInstance,
	run,
	set_global_synced_option,
} from '@/helpers/instance'
import { maxMemoryQueryOptions } from '@/helpers/jre.js'
import { localizeLauncherMessage } from '@/helpers/localize-launcher-message'
import {
	refreshFeatureFlags,
	startFeatureFlagPolling,
	stopFeatureFlagPolling,
} from '@/helpers/modlex-feature-flags'
import {
	hasInstanceCustomizationEntry,
	refreshInstanceCustomization,
} from '@/helpers/modlex-instance-customization'
import { startPing, stopPing } from '@/helpers/modlex-ping'
// ===== ModLEX IMPORTS =====
import {
	modlexAutoAccentFromWallpaper,
	modlexAutoThemeFromWallpaper,
	modlexEffectiveAccent,
	modlexFloatingGlassEffect,
	modlexHideAiAgent,
	// modlexHideMusicTab,
	modlexHideRightSidebar,
	modlexHideScreenshotsTab,
	modlexHideServers,
	modlexNavGlassBlur,
	modlexNavGlassEnabled,
	modlexNavGlassOpacity,
	modlexNotifyAuthUnreachable,
	modlexWallpaperAccent,
	modlexWallpaperLayoutHint,
	modlexWallpaperTheme,
	sanitizeWallpaperLayout,
} from '@/helpers/modlex-settings'
import {
	get as getCreds,
	getAll as getAllCreds,
	login,
	logout,
	removeUser,
	setActive,
} from '@/helpers/mr_auth.ts'
import {
	checkNewYearCatchUp,
	initNewYearGreeting,
	newYearActive,
	newYearDecorEnabled,
	newYearSnowEnabled,
} from '@/helpers/new-year'
import { mergeUrlQuery, parseModrinthLink } from '@/helpers/project-links.ts'
import {
	appSettingsKeys,
	appSettingsQueryOptions,
	get as getSettings,
	set as setSettings,
} from '@/helpers/settings.ts'
import { debugStartup, traceStartupStep } from '@/helpers/startup-debug'
import { get_opening_command, initialize_state } from '@/helpers/state'
import {
	gameOptionsSyncSourcesQueryOptions,
	globalSyncedOptionsQueryOptions,
	initializedSyncedOptionsQueryOptions,
	syncedOptionsKeys,
	syncedServersQueryOptions,
} from '@/helpers/synced-options'
import { syncedPackQueryOptions } from '@/helpers/synced-packs'
import { hasActivePride26Midas, hasMidasBadge } from '@/helpers/user-campaigns.ts'
import { get_user_preferences } from '@/helpers/user-preferences.ts'
import { parse_modrinth_user_link } from '@/helpers/users'
import {
	areUpdatesEnabled,
	checkUpdateChannel,
	enqueueUpdateForInstallation,
	getOS,
	getUpdateSize,
	isDev,
	isNetworkMetered,
	setRestartAfterPendingUpdate,
} from '@/helpers/utils.js'
import { deriveThemeFromAccent, extractWallpaperAccent } from '@/helpers/wallpaper-palette'
import { start_join_server, start_join_singleplayer_world } from '@/helpers/worlds.ts'
import i18n, { setLocale } from '@/i18n.config'
import {
	instanceKeys,
	instanceListQueryOptions,
	screenshotKeys,
} from '@/pages/instance/query-options'
import { createFileDownload } from '@/platform/adapters/file-download'
import { createAppClient } from '@/platform/modrinth-client'
import {
	appUpdateState,
	downloadAvailableAppUpdate,
	getNextAppUpdatePopupTime,
	installAvailableAppUpdate,
	markAppUpdateActionable,
	markAppUpdatePopupShown,
	openAppUpdateChangelog,
	setAppUpdateActions,
} from '@/providers/app-update.ts'
import { createCfContentInstall, provideCfContentInstall } from '@/providers/cf-content-install'
import { createContentInstall, provideContentInstall } from '@/providers/content-install'
import {
	provideAppUpdateDownloadProgress,
	subscribeToDownloadProgress,
} from '@/providers/download-progress.ts'
import { createServerInstall, provideServerInstall } from '@/providers/server-install'
import { setupProviders } from '@/providers/setup'
import { setupAppEventsProvider } from '@/providers/setup/app-events'
import { setupAuthProvider } from '@/providers/setup/auth'
import { setupAppUserPreferencesProvider } from '@/providers/setup/user-preferences.ts'
import { createBreadcrumbManager, provideBreadcrumbManager } from '@/shared/breadcrumbs'
import { appMessages } from '@/utils/app-messages'

// ===== END ModLEX IMPORTS =====
import { AppNotificationManager } from './providers/app-notifications'
import { AppPopupNotificationManager } from './providers/app-popup-notifications'

debugStartup('App setup entered')
const appSettings = useAppSettings()
const appTheme = useTheme()
const quickInstances = useQuickInstanceLimit()
const router = useRouter()
const route = useRoute()
const { channel: appEventChannel, events: appEvents } = setupAppEventsProvider()
useInstanceMetadataRefresh(appEvents)
const breadcrumbManager = createBreadcrumbManager()
provideBreadcrumbManager(breadcrumbManager)

const APP_LEFT_NAV_WIDTH = '4rem'
const APP_SIDEBAR_WIDTH = 300
const INTERCOM_BUBBLE_DEFAULT_PADDING = 20
const credentials = ref()
const storedModrinthAccounts = ref([])
let credentialsRefreshId = 0
const sidebarToggled = ref(true)
watch(
	() => appSettings.toggleSidebar,
	(toggleSidebar) => {
		sidebarToggled.value = !toggleSidebar
	},
)
const forceSidebar = computed(
	() =>
		route.path.startsWith('/browse') ||
		route.path.startsWith('/project') ||
		route.path.startsWith('/user'),
)
const sidebarVisible = computed(() => sidebarToggled.value || forceSidebar.value)

// ===== MODLEX: глобальный фон лаунчера =====
const modlexGlobalBackgroundPreviewUrl = computed(() =>
	modlexGlobalBackgroundPath.value ? convertFileSrc(modlexGlobalBackgroundPath.value) : null,
)

const modlexBgVideoRef = ref(null)
const modlexBgImageRef = ref(null)
const modlexBgCanvasRef = ref(null)
const modlexWallpaperReadyFor = ref(null)

function markWallpaperReady() {
	modlexWallpaperReadyFor.value = modlexGlobalBackgroundPreviewUrl.value
}
// Акцент под обои. Пересчитываем при смене файла или включении тумблера.
let modlexWallpaperAccentRun = 0
// URL, для которого акцент уже посчитан (нужно, чтобы сплэш не уходил раньше,
// чем тема из обоев применится).
const modlexWallpaperAccentDoneFor = ref(null)
// Палитру HTML-обоям пикселями не прочитать — они сами присылают акцент (см. docs/wallpapers)
const modlexHtmlWallpaperPalette = ref('')
watch(
	[
		modlexGlobalBackgroundPreviewUrl,
		modlexAutoAccentFromWallpaper,
		modlexAutoThemeFromWallpaper,
		modlexHtmlWallpaperPalette,
	],
	async ([url, accentOn, themeOn, htmlPalette]) => {
		const run = ++modlexWallpaperAccentRun
		if (!url || (!accentOn && !themeOn)) {
			modlexWallpaperAccent.value = ''
			modlexWallpaperTheme.value = null
			modlexWallpaperAccentDoneFor.value = url
			return
		}
		const kind = modlexGlobalBackgroundIsHtml.value
			? 'html'
			: modlexGlobalBackgroundIsVideo.value
				? 'video'
				: 'image'
		const color = kind === 'html' ? htmlPalette || null : await extractWallpaperAccent(url, kind)
		if (run !== modlexWallpaperAccentRun) return
		modlexWallpaperAccent.value = color ?? ''
		modlexWallpaperTheme.value = color ? deriveThemeFromAccent(color) : null
		modlexWallpaperAccentDoneFor.value = url
	},
	{ immediate: true },
)

// backdrop-filter модалок поверх играющего видео/HTML-обоев пересчитывается каждый кадр и
// сильно лагает (особенно с открытыми настройками) — для анимированных обоев отключаем.
watch(
	() =>
		!!modlexGlobalBackgroundPath.value &&
		modlexGlobalBackgroundAnimated.value &&
		(modlexGlobalBackgroundIsVideo.value ||
			modlexGlobalBackgroundIsHtml.value ||
			modlexGlobalBackgroundIsGif.value),
	(animatedWallpaper) => {
		document.documentElement.classList.toggle('modrinth-parent__no-modal-blurs', animatedWallpaper)
	},
	{ immediate: true },
)

// GIF с выбранным отрезком/кадром паузы рисуется покадрово на canvas (браузер не умеет иначе);
// если декодер недоступен или файл не разобрался — остаётся обычная <img>
const modlexGifDecodeFailed = ref(false)
watch(modlexGlobalBackgroundPath, () => {
	modlexGifDecodeFailed.value = false
})
const modlexGifCanvasMode = computed(() => {
	if (!modlexGlobalBackgroundIsGif.value || !gifDecodingSupported || modlexGifDecodeFailed.value) {
		return false
	}
	const trimmed =
		modlexGlobalBackgroundTrimStart.value > 0 || modlexGlobalBackgroundTrimEnd.value > 0
	return modlexGlobalBackgroundAnimated.value
		? trimmed
		: trimmed || modlexGlobalBackgroundFreezeAt.value >= 0
})

const modlexGlobalBackgroundGifFrozen = computed(
	() => modlexGlobalBackgroundIsGif.value && !modlexGlobalBackgroundAnimated.value,
)

const modlexNavGlassStyle = computed(() =>
	modlexNavGlassEnabled.value
		? {
				background: `color-mix(in srgb, var(--color-raised-bg) ${Math.round(modlexNavGlassOpacity.value * 100)}%, transparent)`,
				backdropFilter: `blur(${modlexNavGlassBlur.value}px) saturate(150%)`,
			}
		: undefined,
)
const modlexWallpaperRootStyle = computed(() => ({
	'--right-bar-width': sidebarReservesSpace.value ? `${APP_SIDEBAR_WIDTH}px` : '0px',
}))
const modlexGlassCornerStyle = computed(() => {
	const mask =
		'radial-gradient(circle at 100% 100%, transparent calc(var(--radius-xl) - 0.5px), #000 var(--radius-xl))'
	return {
		...modlexNavGlassStyle.value,
		left: 'var(--left-bar-width)',
		top: 'var(--top-bar-height)',
		width: 'var(--radius-xl)',
		height: 'var(--radius-xl)',
		maskImage: mask,
		WebkitMaskImage: mask,
	}
})
const modlexWallpaperBoxStyle = computed(() => {
	const base = { opacity: modlexGlobalBackgroundOpacity.value }
	if (modlexNavGlassEnabled.value) {
		return {
			...base,
			left: '0',
			top: '0',
			width: 'calc(100% - var(--right-bar-width))',
			height: '100%',
		}
	}
	return {
		...base,
		left: 'var(--left-bar-width)',
		top: 'var(--top-bar-height)',
		width: 'calc(100% - var(--left-bar-width) - var(--right-bar-width))',
		height: 'calc(100% - var(--top-bar-height))',
		borderTopLeftRadius: 'var(--radius-xl)',
	}
})

const { onPlay: modlexOnBgVideoPlay } = useVideoPauseWatchdog(
	modlexBgVideoRef,
	modlexGlobalBackgroundAnimated,
)

// Отрезок видео и кадр паузы (Настройки → ModLEX → Фон)
const modlexBgTrimActive = computed(
	() =>
		modlexGlobalBackgroundIsVideo.value &&
		modlexGlobalBackgroundAnimated.value &&
		(modlexGlobalBackgroundTrimStart.value > 0 || modlexGlobalBackgroundTrimEnd.value > 0),
)
const modlexBgVideoSrc = computed(() => {
	const url = modlexGlobalBackgroundPreviewUrl.value
	const start = modlexGlobalBackgroundTrimStart.value
	if (modlexGlobalBackgroundAnimated.value) return start > 0 ? `${url}#t=${start}` : url
	const freeze = modlexGlobalBackgroundFreezeAt.value
	return `${url}#t=${freeze >= 0 ? freeze : start > 0 ? start : 0.1}`
})
// Звук видео-обоев: только пока анимация идёт, окно в фокусе и игра не запущена
const { windowFocused: modlexWindowFocused, gameRunning: modlexGameRunning } =
	useLauncherActivity(appEvents)
useVideoAudio(
	modlexBgVideoRef,
	modlexGlobalBackgroundVolume,
	computed(
		() =>
			modlexGlobalBackgroundAnimated.value && modlexWindowFocused.value && !modlexGameRunning.value,
	),
)
useVideoTrim(
	modlexBgVideoRef,
	modlexGlobalBackgroundTrimStart,
	modlexGlobalBackgroundTrimEnd,
	modlexBgTrimActive,
)

function modlexFreezeBgGifFrame() {
	const img = modlexBgImageRef.value
	const canvas = modlexBgCanvasRef.value
	if (!img || !canvas || !img.naturalWidth) return
	canvas.width = img.naturalWidth
	canvas.height = img.naturalHeight
	canvas.getContext('2d')?.drawImage(img, 0, 0)
}

function modlexOnBgImageLoad() {
	if (modlexGlobalBackgroundGifFrozen.value) modlexFreezeBgGifFrame()
	markWallpaperReady()
}

watch(modlexGlobalBackgroundGifFrozen, (frozen) => {
	if (frozen) void nextTick(modlexFreezeBgGifFrame)
})
// ===== /MODLEX =====

// ===== MODLEX: скрытие правой панели =====
// Панель всегда остаётся в DOM (нужно для #sidebar-teleport-target — Browse/
// Discover/страница проекта телепортируют туда фильтры категорий; если убрать
// панель через v-if, цель телепорта тоже исчезает и Vue падает при навигации).
// Два режима, когда modlexHideRightSidebar включён:
// — на forceSidebar-роутах (там нужны телепортированные фильтры категорий) —
//   панель "подглядывает" узкой полоской и выезжает целиком при наведении;
// — на всех остальных роутах — панель просто полностью уезжает за край без
//   намёка и без реакции на наведение, вместо неё — плавающая плашка аккаунта.
const sidebarPeekMode = computed(() => modlexHideRightSidebar.value && forceSidebar.value)
const sidebarFullyHideMode = computed(() => modlexHideRightSidebar.value && !forceSidebar.value)
// Реально резервирует ли панель место в раскладке (грид-колонка --right-bar-width) —
// то же условие, что у класса .sidebar-enabled ниже. При modlexHideRightSidebar
// панель либо полностью уезжает за край, либо "подглядывает" position:fixed
// узкой полоской — в обоих случаях реального места она не занимает, так что
// уведомления не должны сдвигаться на фантомные 300px (--right-bar-width).
const sidebarReservesSpace = computed(() => sidebarVisible.value && !modlexHideRightSidebar.value)
const hostingRouteActive = computed(() => route.path.startsWith('/hosting'))
const hostingUpdateRequired = computed(
	() =>
		hostingRouteActive.value &&
		!!appUpdateState.availableUpdate.value &&
		appUpdateState.updatesEnabled.value,
)
const hostingIntercomIdentityKey = computed(() => {
	const rawServerId = route.params.id
	const serverId = Array.isArray(rawServerId) ? rawServerId[0] : rawServerId
	const userId = credentials.value?.user_id ?? credentials.value?.user?.id ?? 'anonymous'
	return `${userId}:${serverId ?? 'hosting'}`
})
const hostingIntercom = useHostingIntercom({
	enabled: computed(
		() => hostingRouteActive.value && !hostingUpdateRequired.value && !!credentials.value?.session,
	),
	appId: 'ykeritl9',
	fetchToken: fetchIntercomToken,
	identityKey: hostingIntercomIdentityKey,
	horizontalPadding: computed(() =>
		sidebarVisible.value
			? APP_SIDEBAR_WIDTH + INTERCOM_BUBBLE_DEFAULT_PADDING
			: INTERCOM_BUBBLE_DEFAULT_PADDING,
	),
})

const notificationManager = new AppNotificationManager()
provideNotificationManager(notificationManager)
const { handleError, addNotification } = notificationManager

useAppEvent(
	'warning',
	(event) =>
		addNotification({
			title: formatMessage(messages.warning),
			text: localizeLauncherMessage(event.message),
			type: 'warning',
		}),
	appEvents,
)

const popupNotificationManager = new AppPopupNotificationManager()
providePopupNotificationManager(popupNotificationManager)
const { addPopupNotification } = popupNotificationManager

const tauriApiClient = createAppClient()
provideModrinthClient(tauriApiClient)
provideFileDownload(createFileDownload(tauriApiClient, trackExternalFileDownload))
const { data: authenticatedModrinthUser } = useQuery({
	queryKey: computed(() => ['authenticated-user', 'campaigns', credentials.value?.user?.id]),
	queryFn: () => tauriApiClient.labrinth.users_v3.getAuthenticated(),
	enabled: () => !!credentials.value?.session,
	retry: false,
})
useQuery({
	queryKey: computed(() => instanceKeys.sharedEligibility(credentials.value?.user?.id)),
	queryFn: can_current_user_use_shared_instances,
	enabled: () => !!credentials.value?.session && !!credentials.value?.user?.id,
	retry: false,
	staleTime: Infinity,
	refetchOnMount: false,
	refetchOnWindowFocus: false,
	refetchOnReconnect: false,
})
const hasPlus = computed(
	() =>
		!!credentials.value?.user &&
		(hasMidasBadge(credentials.value.user) ||
			hasActivePride26Midas(authenticatedModrinthUser.value?.campaigns?.pride_26)),
)
// MODLEX: ads removed entirely — always report no ads regardless of plan/plus status
const showAd = ref(false)
const adConsentAvailable = ref(false)
providePageContext({
	hierarchicalSidebarAvailable: ref(true),
	showAds: showAd,
	adConsentAvailable,
	floatingActionBarOffsets: {
		left: ref(APP_LEFT_NAV_WIDTH),
		right: computed(() => (sidebarVisible.value ? `${APP_SIDEBAR_WIDTH}px` : '0px')),
	},
	intercomBubble: hostingIntercom.intercomBubble,
	featureFlags: {
		serverRamAsBytesAlwaysOn: computed(() =>
			appSettings.getFeatureFlag('server_ram_as_bytes_always_on'),
		),
	},
	openExternalUrl: (url) => void openUrl(url),
})
provideModalBehavior({
	noblur: computed(() => !appTheme.advancedRendering),
})

const creationIconEditorModal = ref(null)
const creationGeneratedIcon = ref(null)
const creationIconTarget = ref('creation-flow')

const {
	installationModal,
	unknownPackWarningModal,
	fetchExistingInstanceNames,
	handleCreate,
	handleBrowseModpacks,
	searchProjects,
	getLoaderManifest,
	setModpackAlreadyInstalledModal,
	handleModpackDuplicateCreateAnyway,
	handleModpackDuplicateGoToInstance,
	onboardingChecklist,
	tags,
} = setupProviders(
	tauriApiClient,
	notificationManager,
	popupNotificationManager,
	appEvents,
	(iconPath) =>
		creationGeneratedIcon.value?.path === iconPath ? creationGeneratedIcon.value.config : null,
)

async function randomizeCreationIcon() {
	const generated = await creationIconEditorModal.value?.randomizeAndSave()
	if (!generated) return null

	creationGeneratedIcon.value = { path: generated.iconPath, config: generated.config }
	return {
		path: generated.iconPath,
		previewUrl: convertFileSrc(generated.iconPath),
	}
}

function customizeCreationIcon() {
	creationIconTarget.value = 'creation-flow'
	creationIconEditorModal.value?.show()
}

function customizeContentInstallIcon() {
	creationIconTarget.value = 'content-install'
	creationIconEditorModal.value?.show()
}

function onCreationIconSaved(iconPath, config) {
	creationGeneratedIcon.value = { path: iconPath, config }
	if (creationIconTarget.value === 'content-install') {
		modInstallModal.value?.setIcon(iconPath, convertFileSrc(iconPath))
		return
	}

	const context = installationModal.value?.ctx
	if (!context) return

	context.instanceIcon.value = null
	context.instanceIconUrl.value = convertFileSrc(iconPath)
	context.instanceIconPath.value = iconPath
}

const displayedServerInviteNotifications = new Set()
const serverInvitePopupNotificationIds = new Set()
let liveNotificationGeneration = 0
let liveNotificationsEnabled = true

const offline = ref(!navigator.onLine)
window.addEventListener('offline', () => {
	offline.value = true
})
window.addEventListener('online', () => {
	offline.value = false
})

const os = ref('')
const isDevEnvironment = ref(false)

const stateInitialized = ref(false)
const globalSyncedOptionsQuery = useQuery({
	...globalSyncedOptionsQueryOptions(),
	enabled: computed(() => stateInitialized.value),
})
useQueries({
	queries: computed(() =>
		[
			appSettingsQueryOptions(),
			instanceListQueryOptions(),
			maxMemoryQueryOptions(),
			gameSettingsQueryOptions(),
			initializedSyncedOptionsQueryOptions(),
			gameOptionsSyncSourcesQueryOptions(),
			syncedServersQueryOptions(),
			syncedPackQueryOptions('resourcepack'),
			syncedPackQueryOptions('datapack'),
		].map((options) => ({
			...options,
			enabled: stateInitialized.value && options.enabled !== false,
		})),
	),
})

const criticalErrorMessage = ref()

const isMaximized = ref(false)
const isFullscreen = ref(false)

watch([os, isFullscreen], ([osName, fullscreen]) => {
	document.documentElement.classList.toggle('mac-traffic-lights', osName === 'MacOS' && !fullscreen)
})

const authUnreachableDebug = useDebugLogger('AuthReachableChecker')
const authServerQuery = useQuery({
	queryKey: ['authServerReachability'],
	queryFn: async () => {
		await check_reachable()
		authUnreachableDebug('Auth servers are reachable')
		return true
	},
	refetchInterval: 5 * 60 * 1000, // 5 minutes
	retry: false,
	refetchOnWindowFocus: false,
})

// закрытие крестиком действует до перезапуска; насовсем выключается в настройках ModLEX
const authUnreachableDismissed = ref(false)
const authUnreachable = computed(() => {
	if (authServerQuery.isError.value && !authServerQuery.isLoading.value) {
		console.warn('Failed to reach auth servers', authServerQuery.error.value)
		return true
	}
	return false
})

let unlistenEditMenu

function handleEditMenuAction(action) {
	const event = new CustomEvent(`edit-menu:${action}`, { cancelable: true })
	if (document.dispatchEvent(event)) document.execCommand(action)
}

onMounted(async () => {
	try {
		const listeners = await Promise.all([
			listen('edit-menu://undo', () => handleEditMenuAction('undo')),
			listen('edit-menu://redo', () => handleEditMenuAction('redo')),
		])
		unlistenEditMenu = () => listeners.forEach((unlisten) => unlisten())
	} catch (error) {
		handleError(error)
	}
})

// ===== MODLEX: скрытие кнопки серверов =====
const hideServersTab = ref(false)
// const hideMusicTab = ref(false)
const hideScreenshotsTab = ref(false)
const hideContextMenu = ref(null)
const hideMenuTarget = ref(null)
// const { enabled: musicFeatureEnabled } = useFeatureFlag('modlex_music')
// ===== END MODLEX =====

let devModeSecretCodes = []
let devModeSecretBuffer = []

function isEditableTarget(target) {
	if (!(target instanceof HTMLElement)) return false
	return target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable
}

function secretToKeyCodes(secret) {
	return secret
		.split('')
		.map((char) => (/[0-9]/.test(char) ? `Digit${char}` : `Key${char.toUpperCase()}`))
}

async function toggleDevModeFromSecret() {
	appSettings.devMode = !appSettings.devMode
	const currentSettings = await getSettings()
	currentSettings.developer_mode = !!appSettings.devMode
	await setSettings(currentSettings)

	addNotification({
		title: 'ModLEX',
		text: appSettings.devMode ? 'Режим разработчика включён.' : 'Режим разработчика выключен.',
		type: appSettings.devMode ? 'success' : 'info',
	})
}

function handleDevModeSecretKeydown(event) {
	if (!devModeSecretCodes.length || isEditableTarget(event.target)) return
	// Работает только при открытых настройках — не ловит нажатия по всему приложению
	if (!appSettingsModal.value?.isSettingsOpen) return

	devModeSecretBuffer = [...devModeSecretBuffer, event.code].slice(-devModeSecretCodes.length)

	if (devModeSecretBuffer.every((code, i) => code === devModeSecretCodes[i])) {
		devModeSecretBuffer = []
		toggleDevModeFromSecret()
	}
}
// ===== END MODLEX =====

// ===== MODLEX: стартовый гейт бета-сборки =====
// Если appVersion содержит "-beta" (сборка собрана из бета-тега) и локально
// ещё нет подтверждённого modlex_beta_verified — блокируем доступ к
// приложению до ввода кода тестировщика. Отдельно от modlex_update_channel:
// тот управляет тем, какие обновления апп проверяет, а этот гейт — можно ли
// вообще пользоваться уже запущенной бета-сборкой (защита от утечки exe).
const isBetaBuild = ref(false)
const betaGateModal = ref()
const betaGateBlocking = ref(true)
const betaGateNeeded = ref(false)

async function onBetaGateApproved() {
	const currentSettings = await getSettings()
	currentSettings.modlex_beta_verified = true
	currentSettings.modlex_update_channel = 'beta'
	await setSettings(currentSettings)
	setTimeout(() => {
		betaGateBlocking.value = false
		betaGateModal.value?.hide()
	}, 1200)
}
// ===== END MODLEX =====

onMounted(async () => {
	// ===== MODLEX: подключаем слушатель секретной фразы независимо и раньше
	// всего остального — чтобы сбой в другой части onMounted (сеть и т.п.) не
	// помешал ему зарегистрироваться =====
	try {
		const appVersion = await getVersion()
		devModeSecretCodes = secretToKeyCodes(`modlex${appVersion.replace(/\D/g, '')}bgfc`)
		window.addEventListener('keydown', handleDevModeSecretKeydown)

		isBetaBuild.value = appVersion.includes('-beta')
	} catch (err) {
		console.error('[devMode secret] не удалось подключить слушатель:', err)
	}
	// ===== END MODLEX =====

	// Проверяем фича-флаги раньше всего остального — чтобы залоченные функции
	// были заблокированы уже к моменту, когда пользователь может куда-то кликнуть
	await refreshFeatureFlags()
	startFeatureFlagPolling()

	// ===== MODLEX: решение по гейту бета-сборки — после refreshFeatureFlags(),
	// чтобы учитывать актуальный remote-флаг beta_tester_gate (можно удалённо
	// отключить требование кода без новой сборки — см. flags.json). =====
	if (isBetaBuild.value && useFeatureFlag('beta_tester_gate').enabled.value) {
		try {
			const currentSettings = await getSettings()
			if (!currentSettings.modlex_beta_verified) {
				betaGateBlocking.value = true
				// Модалка живёт под v-if="stateInitialized" — до этого момента
				// её ref ещё не существует, .show() тут был бы молчаливым no-op.
				// Реальный показ — в watch(stateInitialized, ...) ниже.
				betaGateNeeded.value = true
			}
		} catch (err) {
			console.error('[beta gate] не удалось проверить состояние:', err)
		}
	}
	// ===== END MODLEX =====

	// ===== MODLEX: бета-сборка всегда сидит на бета-канале обновлений
	// (ОДНОРАЗОВАЯ коррекция, см. modlex_channel_sync_done) =====
	// modlex_update_channel обычно выставляется в onBetaGateApproved() при
	// первом прохождении гейта — но если он был пройден до того, как это
	// появилось (или значение как-то иначе осталось "stable"), бета-сборка
	// молча проверяет обновления по публичному манифесту и никогда не
	// находит новее себя. Раз бинарник и так -beta, канал обязан быть beta —
	// без этого тумблер "включить бета-канал" в настройках вводит в
	// заблуждение (он уже как бы включён самим фактом сборки).
	//
	// ВАЖНО: это должно сработать только ОДИН раз (флаг modlex_channel_sync_done)
	// — иначе при КАЖДОМ перезапуске бета-сборка молча перетирала бы ручной
	// выбор пользователя, например кнопку "Вернуться на публичный канал" в
	// настройках, которая иначе выглядела бы так, будто ничего не происходит.
	if (isBetaBuild.value) {
		try {
			const currentSettings = await getSettings()
			if (!currentSettings.modlex_channel_sync_done) {
				if (currentSettings.modlex_update_channel !== 'beta') {
					currentSettings.modlex_update_channel = 'beta'
				}
				currentSettings.modlex_channel_sync_done = true
				await setSettings(currentSettings)
			}
		} catch (err) {
			console.error('[beta channel sync] не удалось синхронизировать канал:', err)
		}
	}
	// ===== END MODLEX =====

	await useCheckDisableMouseover()

	document.querySelector('body').addEventListener('click', handleClick)
	document.querySelector('body').addEventListener('auxclick', handleAuxClick)
	document.querySelector('body').addEventListener('contextmenu', handleContextMenu)

	checkUpdates()

	// ===== MODLEX: загружаем настройки и новости =====
	hideServersTab.value = modlexHideServers.value
	// hideMusicTab.value = modlexHideMusicTab.value
	hideScreenshotsTab.value = modlexHideScreenshotsTab.value
	startPing()

	// Слушаем изменения настроек
	window.addEventListener('modlex-settings-changed', () => {
		hideServersTab.value = modlexHideServers.value
		// hideMusicTab.value = modlexHideMusicTab.value
		hideScreenshotsTab.value = modlexHideScreenshotsTab.value
	})
	// ===== END MODLEX =====
})

onUnmounted(async () => {
	document.querySelector('body').removeEventListener('click', handleClick)
	document.querySelector('body').removeEventListener('auxclick', handleAuxClick)
	window.removeEventListener('keydown', handleDevModeSecretKeydown)
	document.querySelector('body').removeEventListener('contextmenu', handleContextMenu)
	unlistenEditMenu?.()
	clearDelayedUpdatePopup()
	stopFeatureFlagPolling()
	stopPing()

	await unlistenUpdateDownload?.()
})

const { formatMessage } = useVIntl()
const formatBytes = useFormatBytes()

const messages = defineMessages({
	warning: { id: 'app.notification.warning', defaultMessage: 'Warning' },
	updateDownloadMissingVersion: {
		id: 'app.update.download-error.missing-version',
		defaultMessage: 'Failed to download update: no version available',
	},
	updateInstalledToastTitle: {
		id: 'app.update.complete-toast.title',
		defaultMessage: 'Version {version} was successfully installed!',
	},
	updateInstalledToastText: {
		id: 'app.update.complete-toast.text',
		defaultMessage: 'Click here to view the changelog.',
	},
	authUnreachableHeader: {
		id: 'app.auth-servers.unreachable.header',
		defaultMessage: 'Cannot reach authentication servers',
	},
	authUnreachableBody: {
		id: 'app.auth-servers.unreachable.body',
		defaultMessage:
			'Minecraft authentication servers may be down right now. Check your internet connection and try again later.',
	},
	home: {
		id: 'app.nav.home',
		defaultMessage: 'Home',
	},
	modrinthHosting: {
		id: 'app.nav.modrinth-hosting',
		defaultMessage: 'Modrinth Hosting',
	},
	screenshots: {
		id: 'app.nav.screenshots',
		defaultMessage: 'Screenshots',
	},
	createNewInstance: {
		id: 'app.nav.create-new-instance',
		defaultMessage: 'Create new instance',
	},
	modrinthAccount: {
		id: 'app.nav.modrinth-account',
		defaultMessage: 'Modrinth account',
	},
	viewProfile: {
		id: 'app.nav.view-profile',
		defaultMessage: 'View profile',
	},
	addFriend: {
		id: 'friends.action.add-friend',
		defaultMessage: 'Add a friend',
	},
	signInToModrinthAccount: {
		id: 'app.nav.sign-in-to-modrinth-account',
		defaultMessage: 'Sign into Modrinth',
	},
	loadingProfile: {
		id: 'app.nav.loading-profile',
		defaultMessage: 'Loading profile...',
	},
	switchAccount: {
		id: 'app.nav.switch-account',
		defaultMessage: 'Switch account',
	},
	addAccount: {
		id: 'app.nav.add-account',
		defaultMessage: 'Add account',
	},
	removeAccount: {
		id: 'app.nav.remove-account',
		defaultMessage: 'Remove account',
	},
	sidebarHideTab: {
		id: 'app.nav.hide-sidebar-tab',
		defaultMessage: 'Hide from sidebar',
	},
	restarting: {
		id: 'app.restarting',
		defaultMessage: 'Restarting...',
	},
	upgradeToModrinthPlus: {
		id: 'app.nav.upgrade-to-modrinth-plus',
		defaultMessage: 'Upgrade to Modrinth+',
	},
})

// ModLEX: обои и авто-тема из них грузятся локально, но не мгновенно. Сплэш
// должен закрывать этот момент, иначе после него на пару секунд видно голый фон,
// а затем интерфейс «перекрашивается» под палитру обоев.
async function waitForWallpaperVisuals() {
	const url = modlexGlobalBackgroundPreviewUrl.value
	if (!url) return
	await new Promise((resolve) => {
		const stop = watch(
			() =>
				modlexGlobalBackgroundPreviewUrl.value !== url ||
				(modlexWallpaperReadyFor.value === url && modlexWallpaperAccentDoneFor.value === url),
			(ready) => {
				if (ready) finish()
			},
			{ flush: 'post' },
		)
		const timer = setTimeout(finish, 10_000)
		function finish() {
			stop()
			clearTimeout(timer)
			resolve()
		}
		if (modlexWallpaperReadyFor.value === url && modlexWallpaperAccentDoneFor.value === url) {
			finish()
		}
	})
	await nextTick()
}

async function setupApp() {
	tags.initialize()
	await traceStartupStep('Initialize onboarding checklist', () => onboardingChecklist.initialize())

	const {
		native_decorations,
		theme,
		locale,
		telemetry,
		hide_nametag_skins_page,
		advanced_rendering,
		toggle_sidebar,
		sync_theme_across_devices,
		sync_behavior_across_devices,
		sync_features_across_devices,
		show_files_tab_in_instances,
		show_worlds_tab_in_instances,
		show_screenshots_tab_in_instances,
		show_skin_selector_in_sidebar,
		refocus_on_game_close,
		compact_instance_cards,
		show_play_time,
		warn_on_unknown_modpacks,
		skip_non_essential_warnings,
		show_jump_in,
		always_show_copy_details,
		hide_installed_modpacks,
		advanced_filters_collapsed,
		dismissed_photosensitivity_filter_warning,
		friends_active_collapsed,
		friends_online_collapsed,
		friends_offline_collapsed,
		friends_pending_collapsed,
		developer_mode,
		feature_flags,
		pending_update_toast_for_version,
	} = await traceStartupStep('Read startup settings', getSettings)

	// Initialize locale from saved settings
	if (locale) {
		await traceStartupStep('Apply startup locale', () => setLocale(locale))
	}

	Object.assign(appSettings.featureFlags, feature_flags)
	isMaximized.value = await traceStartupStep('Read window maximized state', () =>
		getCurrentWindow().isMaximized(),
	)
	isFullscreen.value = await traceStartupStep('Read window fullscreen state', () =>
		getCurrentWindow().isFullscreen(),
	)
	os.value = await traceStartupStep('Read operating system', getOS)
	const dev = await traceStartupStep('Read development mode', isDev)
	isDevEnvironment.value = dev
	const version = await traceStartupStep('Read app version', getVersion)
	appSettings.nativeDecorations = native_decorations
	if (os.value !== 'MacOS') {
		await traceStartupStep('Apply window decorations', () =>
			getCurrentWindow().setDecorations(native_decorations),
		)
	}

	appTheme.preferred = theme
	appTheme.advancedRendering = advanced_rendering
	appTheme.syncAcrossDevices = sync_theme_across_devices
	appSettings.syncBehaviorAcrossDevices = sync_behavior_across_devices
	appSettings.syncFeaturesAcrossDevices = sync_features_across_devices
	appSettings.hideNametagSkinsPage = hide_nametag_skins_page
	appSettings.toggleSidebar = toggle_sidebar
	appSettings.showFilesTabInInstances = show_files_tab_in_instances
	appSettings.showWorldsTabInInstances = show_worlds_tab_in_instances
	appSettings.showScreenshotsTabInInstances = show_screenshots_tab_in_instances
	appSettings.showSkinSelectorInSidebar = show_skin_selector_in_sidebar
	appSettings.refocusOnGameClose = refocus_on_game_close
	appSettings.compactInstanceCards = compact_instance_cards
	appSettings.showPlayTime = show_play_time
	appSettings.warnOnUnknownModpacks = warn_on_unknown_modpacks
	appSettings.skipNonEssentialWarnings = skip_non_essential_warnings
	appSettings.showJumpIn = show_jump_in
	appSettings.alwaysShowCopyDetails = always_show_copy_details
	appSettings.hideInstalledModpacks = hide_installed_modpacks
	appSettings.advancedFiltersCollapsed = advanced_filters_collapsed
	appSettings.dismissedPhotosensitivityFilterWarning = dismissed_photosensitivity_filter_warning
	appSettings.friendsActiveCollapsed = friends_active_collapsed
	appSettings.friendsOnlineCollapsed = friends_online_collapsed
	appSettings.friendsOfflineCollapsed = friends_offline_collapsed
	appSettings.friendsPendingCollapsed = friends_pending_collapsed
	appSettings.devMode = developer_mode
	// Сплэш не снимаем, пока не применены обои и посчитанная по ним тема/акцент.
	await traceStartupStep('Load global background', refreshGlobalBackground).catch((error) => {
		console.warn('Failed to load global background settings.', error)
	})
	stateInitialized.value = true
	debugStartup('App state initialized')
	await traceStartupStep('Render initialized app', nextTick)
	await traceStartupStep('Wait for wallpaper visuals', waitForWallpaperVisuals)
	await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)))
	loading.end(startupVisualsToken)
	await newUpdateModal.value?.notifyForVersion(version, pending_update_toast_for_version)

	await traceStartupStep('Register window resize listener', () =>
		getCurrentWindow().onResized(async () => {
			isMaximized.value = await getCurrentWindow().isMaximized()
			isFullscreen.value = await getCurrentWindow().isFullscreen()
		}),
	)

	if (telemetry) {
		initAnalytics()
		if (dev) debugAnalytics()
		trackEvent('Launched', { version, dev })
	}

	const osType = await traceStartupStep('Read operating system type', async () => type())
	if (osType === 'macos') {
		document.getElementsByTagName('html')[0].classList.add('mac')
	} else {
		document.getElementsByTagName('html')[0].classList.add('windows')
	}

	fetch(`https://api.modrinth.com/appCriticalAnnouncement.json?version=${version}`)
		.then((response) => response.json())
		.then((res) => {
			if (res && res.header && res.body) {
				criticalErrorMessage.value = res
			}
		})
		.catch(() => {
			console.log(
				`No critical announcement found at https://api.modrinth.com/appCriticalAnnouncement.json?version=${version}`,
			)
		})

	traceStartupStep('Read opening command', get_opening_command).then(handleCommand)
	traceStartupStep('Refresh startup credentials', fetchCredentials)

	if (pending_update_toast_for_version !== null) {
		const settings = await traceStartupStep(
			'Read settings to clear update notification',
			getSettings,
		)
		settings.pending_update_toast_for_version = null
		await traceStartupStep('Clear update notification', () => setSettings(settings))
	}
}

const stateFailed = ref(false)
const { loading, canNavigateBack, canNavigateForward, onSuspensePending, onSuspenseResolve } =
	useRouteLoading({ stateInitialized, stateFailed })
const startupVisualsToken = loading.begin('Startup visuals')
provideLoadingState(loading)

traceStartupStep('Initialize backend state', () => initialize_state(appEventChannel))
	.then(() => {
		traceStartupStep('Initialize frontend state', setupApp).catch((err) => {
			stateFailed.value = true
			console.error(err)
			error.showError(err, null, false, 'state_init')
		})
	})
	.catch((err) => {
		stateFailed.value = true
		console.error('Failed to initialize app', err)
		error.showError(err, null, false, 'state_init')
	})

const handleClose = async () => {
	await saveWindowState(StateFlags.ALL)
	await getCurrentWindow().close()
}

const queryClient = useQueryClient()

// ===== MODLEX: показ гейта бета-сборки =====
// Отдельный watch, а не проверка внутри watch(stateInitialized) ниже — тот
// срабатывает только один раз на переход false→true, а betaGateNeeded может
// стать true как до, так и после этого перехода (порядок не гарантирован,
// зависит от скорости асинхронных проверок версии/настроек). computed
// пересчитывается при изменении любого из двух флагов, так что сработает
// независимо от того, что случилось раньше.
const shouldShowBetaGate = computed(() => stateInitialized.value && betaGateNeeded.value)
watch(shouldShowBetaGate, (show) => {
	if (show) {
		betaGateNeeded.value = false
		nextTick(() => betaGateModal.value?.show())
	}
})
// ===== END MODLEX =====

watch(stateInitialized, (ready) => {
	if (ready) {
		void checkNewYearCatchUp()
		queryClient.prefetchQuery({
			queryKey: ['servers'],
			queryFn: async () => {
				const response = await tauriApiClient.archon.servers_v0.list({ limit: 100 })
				const hasMedalServers = response.servers.some((s) => s.is_medal)
				if (hasMedalServers) {
					const subscriptions = await tauriApiClient.labrinth.billing_internal.getSubscriptions()
					for (const server of response.servers) {
						if (server.is_medal) {
							const sub = subscriptions.find((s) => s.metadata?.id === server.server_id)
							if (sub) {
								server.medal_expires = new Date(
									new Date(sub.created).getTime() + 5 * 86400000,
								).toISOString()
							}
						}
					}
				}
				return response
			},
			staleTime: 30_000,
		})
		queryClient.prefetchQuery({
			queryKey: ['billing', 'subscriptions'],
			queryFn: () => tauriApiClient.labrinth.billing_internal.getSubscriptions(),
			staleTime: 30_000,
		})
		queryClient.prefetchQuery({
			queryKey: ['billing', 'payments'],
			queryFn: () => tauriApiClient.labrinth.billing_internal.getPayments(),
			staleTime: 30_000,
		})
	}
})

const error = useError()
const errorModal = ref()
const minecraftAuthErrorModal = ref()
const minecraftRequiredModal = ref()

const contentInstall = createContentInstall({ router, handleError, appEvents })
provideContentInstall(contentInstall)
const {
	instances: contentInstallInstances,
	compatibleLoaders: contentInstallLoaders,
	gameVersions: contentInstallGameVersions,
	loading: contentInstallLoading,
	defaultTab: contentInstallDefaultTab,
	preferredLoader: contentInstallPreferredLoader,
	preferredGameVersion: contentInstallPreferredGameVersion,
	releaseGameVersions: contentInstallReleaseGameVersions,
	projectInfo: contentInstallProjectInfo,
	handleInstallToInstance,
	handleCreateAndInstall,
	prepareNewInstance,
	handleNavigate: handleContentInstallNavigate,
	handleCancel: handleContentInstallCancel,
	setContentInstallModal,
	setModpackAlreadyInstalledModal: setContentInstallModpackAlreadyInstalledModal,
	handleModpackDuplicateCreateAnyway: handleContentInstallModpackDuplicateCreateAnyway,
	handleModpackDuplicateGoToInstance: handleContentInstallModpackDuplicateGoToInstance,
	setIncompatibilityWarningModal: setContentIncompatibilityWarningModal,
	incompatibilityWarningVersions: contentInstallIncompatibilityWarningVersions,
	incompatibilityWarningCurrentGameVersion: contentInstallIncompatibilityWarningCurrentGameVersion,
	incompatibilityWarningCurrentLoader: contentInstallIncompatibilityWarningCurrentLoader,
	incompatibilityWarningProjectType: contentInstallIncompatibilityWarningProjectType,
	incompatibilityWarningProjectIconUrl: contentInstallIncompatibilityWarningProjectIconUrl,
	incompatibilityWarningProjectName: contentInstallIncompatibilityWarningProjectName,
	incompatibilityWarningMessage: contentInstallIncompatibilityWarningMessage,
	incompatibilityWarningInstalling: contentInstallIncompatibilityWarningInstalling,
	handleIncompatibilityWarningInstall: handleContentInstallIncompatibilityWarningInstall,
	handleIncompatibilityWarningCancel: handleContentInstallIncompatibilityWarningCancel,
} = contentInstall

// MODLEX: CF-аналог того же паттерна — своя модалка выбора/создания
// инстанции для CurseForge-модов (см. providers/cf-content-install.ts про
// причину, почему это не может быть просто веткой в contentInstall выше).
const cfContentInstall = createCfContentInstall({ router, handleError })
provideCfContentInstall(cfContentInstall)
const {
	instances: cfContentInstallInstances,
	compatibleLoaders: cfContentInstallLoaders,
	gameVersions: cfContentInstallGameVersions,
	loading: cfContentInstallLoading,
	defaultTab: cfContentInstallDefaultTab,
	projectInfo: cfContentInstallProjectInfo,
	handleInstallToInstance: handleCfInstallToInstance,
	handleCreateAndInstall: handleCfCreateAndInstall,
	handleNavigate: handleCfContentInstallNavigate,
	handleCancel: handleCfContentInstallCancel,
	setModal: setCfContentInstallModal,
} = cfContentInstall

async function prepareCreationProjectInstall(projectId, projectType) {
	if (projectType === 'modpack') {
		await contentInstall.install(
			projectId,
			null,
			null,
			'CreationModalProject',
			undefined,
			(instanceId) => void router.push(`/instance/${encodeURIComponent(instanceId)}`),
		)
		return null
	}

	await prepareNewInstance(projectId)
	const info = contentInstallProjectInfo.value
	if (!info) throw new Error(`Project information is unavailable: '${projectId}'`)

	return {
		projectId,
		title: info.title,
		iconUrl: info.iconUrl,
		link: info.link,
		owner: info.owner,
		compatibleLoaders: [...contentInstallLoaders.value],
		gameVersions: [...contentInstallGameVersions.value],
		releaseGameVersions: new Set(contentInstallReleaseGameVersions.value),
	}
}

const serverInstall = createServerInstall({
	router,
	handleError,
	popupNotificationManager,
	appEvents,
})
provideServerInstall(serverInstall)
const {
	setInstallToPlayModal: setServerInstallToPlayModal,
	setUpdateToPlayModal: setServerUpdateToPlayModal,
	setAddServerToInstanceModal: setServerAddServerToInstanceModal,
	playServerProject,
} = serverInstall

const modInstallModal = ref()
const cfModInstallModal = ref()
const modpackAlreadyInstalledModal = ref()
const contentInstallModpackAlreadyInstalledModal = ref()
const addServerToInstanceModal = ref()
const incompatibilityWarningModal = ref()
const installToPlayModal = ref()
const sharedInstanceInviteHandler = ref()
const updateToPlayModal = ref()

const modrinthLoginModal = ref()
const appSettingsModal = ref()
const newUpdateModal = ref()

const settingsActions = provideSettingsActions({
	openSettings: () => appSettingsModal.value?.show(),
	openProfile: () => appSettingsModal.value?.showProfile(),
	openFeatureFlags: () => appSettingsModal.value?.showFeatureFlags(),
	openSyncedOptions: () => appSettingsModal.value?.showSyncedOptions(),
	openInstanceDefaults: (tab) => appSettingsModal.value?.showInstanceDefaults(tab),
})

watch(incompatibilityWarningModal, (modal) => {
	if (modal) {
		setContentIncompatibilityWarningModal(modal)
	}
})

const authProvider = setupAuthProvider(credentials, async (_redirectPath, flow, options) => {
	if (options?.showModal === false) {
		await signIn(flow)
	} else {
		await requestSignIn(flow)
	}
})

const userPreferences = setupAppUserPreferencesProvider(authProvider, notificationManager)
let userPreferencesSync = Promise.resolve()

watch(
	[userPreferences.preferences, stateInitialized],
	([preferences, initialized]) => {
		if (!preferences || !initialized) return

		userPreferencesSync = userPreferencesSync
			.then(async () => {
				const settings = await getSettings()
				const selectedTheme = preferences.appearance.auto ? 'system' : preferences.appearance.theme
				const userId = credentials.value?.user_id ?? credentials.value?.user?.id
				if (userId) {
					rememberAccountAppearance(userId, preferences.appearance)
				}
				if (appTheme.syncAcrossDevices && isDarkTheme(preferences.appearance.theme)) {
					appTheme.preferredDark = preferences.appearance.theme
				}
				const locale = preferences.localization.locale
				const behavior = preferences.behavior
				let settingsChanged = false

				if (appTheme.syncAcrossDevices && appTheme.preferred !== selectedTheme) {
					appTheme.preferred = selectedTheme
				}
				if (i18n.global.locale.value !== locale) {
					await setLocale(locale)
				}

				if (appTheme.syncAcrossDevices && settings.theme !== selectedTheme) {
					settings.theme = selectedTheme
					settingsChanged = true
				}
				if (settings.locale !== locale) {
					settings.locale = locale
					settingsChanged = true
				}

				if (behavior && appSettings.syncBehaviorAcrossDevices) {
					const behaviorSettings = {
						refocus_on_game_close: 'refocusOnGameClose',
						compact_instance_cards: 'compactInstanceCards',
						show_play_time: 'showPlayTime',
						warn_on_unknown_modpacks: 'warnOnUnknownModpacks',
						skip_non_essential_warnings: 'skipNonEssentialWarnings',
					}
					for (const [key, stateKey] of Object.entries(behaviorSettings)) {
						const value = behavior[key] ?? settings[key]
						appSettings[stateKey] = value
						if (settings[key] !== value) {
							settings[key] = value
							settingsChanged = true
						}
					}

					appSettings.toggleSidebar = behavior.hide_right_sidebar
					appSettings.hideNametagSkinsPage = behavior.hide_nametag

					if (settings.hide_on_process_start !== behavior.minimize_app) {
						settings.hide_on_process_start = behavior.minimize_app
						settingsChanged = true
					}
					if (settings.toggle_sidebar !== behavior.hide_right_sidebar) {
						settings.toggle_sidebar = behavior.hide_right_sidebar
						settingsChanged = true
					}
					if (settings.hide_nametag_skins_page !== behavior.hide_nametag) {
						settings.hide_nametag_skins_page = behavior.hide_nametag
						settingsChanged = true
					}
				}

				if (behavior && appSettings.syncFeaturesAcrossDevices) {
					const featureSettings = {
						show_jump_in: 'showJumpIn',
						show_files_tab_in_instances: 'showFilesTabInInstances',
						show_worlds_tab_in_instances: 'showWorldsTabInInstances',
						show_screenshots_tab_in_instances: 'showScreenshotsTabInInstances',
						show_skin_selector_in_sidebar: 'showSkinSelectorInSidebar',
					}
					for (const [key, stateKey] of Object.entries(featureSettings)) {
						const value = behavior[key] ?? settings[key]
						appSettings[stateKey] = value
						if (settings[key] !== value) {
							settings[key] = value
							settingsChanged = true
						}
					}
					if (typeof behavior.quick_instance_count === 'number') {
						quickInstances.setLimit(behavior.quick_instance_count)
					}

					const showAllScreenshots = behavior.show_all_screenshots
					if (typeof showAllScreenshots === 'boolean') {
						const globalSyncedOptions =
							globalSyncedOptionsQuery.data.value ??
							(await queryClient.fetchQuery(globalSyncedOptionsQueryOptions()))
						if (globalSyncedOptions.screenshots !== showAllScreenshots) {
							const updatedGlobalSyncedOptions = await set_global_synced_option(
								'screenshots',
								showAllScreenshots,
							)
							queryClient.setQueryData(syncedOptionsKeys.global, updatedGlobalSyncedOptions)
							await queryClient.invalidateQueries({ queryKey: screenshotKeys.all })
						}
					}
				}

				if (settingsChanged) {
					await setSettings(settings)
					queryClient.setQueryData(appSettingsKeys.all, settings)
				}
			})
			.catch(handleError)
	},
	{ immediate: true },
)

async function validateSession(sessionToken) {
	try {
		const response = await tauriFetch(`${config.labrinthBaseUrl}/v2/user`, {
			method: 'GET',
			headers: { Authorization: sessionToken },
		})
		if (response.status === 401) return false
		return true
	} catch {
		return true
	}
}

async function fetchCredentials() {
	const hadSession = !!credentials.value?.session
	const refreshId = ++credentialsRefreshId
	credentials.value = undefined

	const creds = await traceStartupStep('Read stored credentials', getCreds).catch(handleError)
	if (refreshId !== credentialsRefreshId) return
	if (!creds && hadSession) clearLiveNotifications()

	if (creds && creds.user_id) {
		if (
			creds.session &&
			!(await traceStartupStep('Validate stored session', () => validateSession(creds.session)))
		) {
			if (refreshId !== credentialsRefreshId) return

			clearLiveNotifications()
			await removeUser(creds.user_id).catch(handleError)
			if (refreshId !== credentialsRefreshId) return

			credentials.value = null
			liveNotificationsEnabled = false
			await fetchStoredModrinthAccounts()
			return
		}
		creds.user = await traceStartupStep('Fetch signed-in user', () =>
			get_user(creds.user_id, 'bypass'),
		).catch(handleError)
		if (refreshId !== credentialsRefreshId) return
	}
	credentials.value = creds ?? null
	liveNotificationsEnabled = !!creds?.session
	await traceStartupStep('Load stored account profiles', fetchStoredModrinthAccounts)
}

async function signIn(flow = 'sign-in', addAccount = false) {
	try {
		await login(flow, addAccount)
		await fetchCredentials()
	} catch (error) {
		if (error?.code === 'login_canceled') {
			// user closed the login window
		} else {
			handleError(error)
		}
	}
}

async function requestSignIn(flow = 'sign-in', addAccount = false) {
	await modrinthLoginModal.value?.showSigningIn(flow, addAccount)
}

async function requestModrinthAuth(flow = 'sign-in', addAccount = false) {
	await signIn(flow, addAccount)
	return !!credentials.value?.session
}

async function logOut() {
	if (!credentials.value?.user) return
	await completeAccountSwitch(() => logout())
}

async function fetchStoredModrinthAccounts() {
	const all = (await getAllCreds().catch(handleError)) ?? []
	const ids = all.map((account) => account.user_id)
	const users = ids.length ? ((await get_user_many(ids).catch(handleError)) ?? []) : []
	const usersById = new Map(users.map((user) => [user.id, user]))

	storedModrinthAccounts.value = all.map((account) => ({
		...account,
		user: usersById.get(account.user_id) ?? {
			id: account.user_id,
			username: account.user_id,
			avatar_url: null,
			role: 'developer',
		},
	}))
}

const accountSwitcherAccounts = computed(() => {
	const currentId = credentials.value?.session ? credentials.value.user_id : null

	return storedModrinthAccounts.value.map((account) => ({
		...account,
		optionId: `account-${account.user_id}`,
		current: account.user_id === currentId,
	}))
})

const profileButtonTooltip = computed(() => {
	if (credentials.value === undefined) return formatMessage(messages.loadingProfile)
	if (credentials.value?.user) return formatMessage(messages.modrinthAccount)
	return formatMessage(messages.signInToModrinthAccount)
})

const accountSwitcherOptions = computed(() => [
	...accountSwitcherAccounts.value.map((account) => ({
		id: account.optionId,
		label: account.user.username,
		selected: account.current,
		action: () => switchModrinthAccount(account),
		trailingAction: {
			label: formatMessage(messages.removeAccount),
			icon: XIcon,
			color: 'red',
			action: () => forgetModrinthAccount(account.user_id),
		},
	})),
	{
		type: 'divider',
	},
	{
		id: 'add-account',
		label: formatMessage(messages.addAccount),
		icon: PlusIcon,
		action: () => requestSignIn('sign-in', true),
	},
])

const isSwitchingAccount = ref(false)

async function persistAppearanceTheme(appearance) {
	const selectedTheme = appearance.auto ? 'system' : appearance.theme
	appTheme.applyAccountAppearance(appearance)
	const settings = await getSettings()
	if (settings.theme !== selectedTheme) {
		settings.theme = selectedTheme
		await setSettings(settings)
	}
}

async function completeAccountSwitch(task) {
	isSwitchingAccount.value = true
	await nextTick()
	try {
		await task()
		window.location.reload()
	} catch (error) {
		isSwitchingAccount.value = false
		handleError(error)
	}
}

async function switchModrinthAccount(account) {
	if (account.current) return

	const cached = getAccountAppearance(account.user_id)
	if (cached) await persistAppearanceTheme(cached)
	await nextTick()

	await completeAccountSwitch(async () => {
		await setActive(account.user_id)
		if (cached) return

		try {
			const preferences = await get_user_preferences(account.user_id)
			rememberAccountAppearance(account.user_id, preferences.appearance)
			await persistAppearanceTheme(preferences.appearance)
			await nextTick()
		} catch {
			// no saved appearance for this account
		}
	})
}

async function forgetModrinthAccount(userId) {
	const isCurrent = credentials.value?.user_id === userId && !!credentials.value?.session
	if (isCurrent) {
		await completeAccountSwitch(() => removeUser(userId))
		return
	}

	await removeUser(userId).catch(handleError)
	await fetchStoredModrinthAccounts()
}

const modrinthAccountMenuOptions = computed(() => [
	{
		id: 'view-profile',
		label: formatMessage(messages.viewProfile),
		icon: UserIcon,
		action: () => router.push(`/user/${encodeURIComponent(credentials.value.user.username)}`),
	},
	{
		id: 'plus',
		label: formatMessage(messages.upgradeToModrinthPlus),
		icon: ArrowBigUpDashIcon,
		type: 'link',
		href: 'https://modrinth.plus?app',
		target: '_blank',
		tone: 'purple',
		shown: !hasPlus.value,
	},
	{
		id: 'add-friend',
		label: formatMessage(messages.addFriend),
		icon: UserPlusIcon,
		action: () => sidebar.value?.showAddFriendModal(),
	},
	{
		id: 'flags',
		label: formatMessage(commonSettingsMessages.featureFlags),
		icon: ToggleRightIcon,
		shown: appSettings.devMode,
		action: settingsActions.openFeatureFlags,
	},
	{
		type: 'divider',
	},
	{
		id: 'switch-account',
		label: formatMessage(messages.switchAccount),
		icon: ArrowLeftRightIcon,
		type: 'submenu',
		options: accountSwitcherOptions.value,
	},
	{
		id: 'sign-out',
		label: formatMessage(commonMessages.signOutButton),
		icon: LogOutIcon,
		tone: 'red',
		action: () => logOut(),
	},
])

async function fetchIntercomToken() {
	const creds = await getCreds()
	if (!creds?.session) {
		throw new Error('Not authenticated')
	}

	const params = new URLSearchParams()
	const rawServerId = route.params.id
	const serverId = Array.isArray(rawServerId) ? rawServerId[0] : rawServerId
	if (route.path.startsWith('/hosting/manage/') && typeof serverId === 'string') {
		params.set('server_id', serverId)
	}
	const query = params.size > 0 ? `?${params.toString()}` : ''

	const response = await tauriFetch(`${config.siteUrl}/api/intercom/messenger-jwt${query}`, {
		method: 'GET',
		headers: {
			Authorization: `Bearer ${creds.session}`,
		},
	})
	if (!response.ok) {
		throw new Error(`Failed to fetch Intercom token: ${response.status}`)
	}
	return await response.json()
}

onMounted(() => {
	invoke('show_window')
	void initNewYearGreeting()

	error.setErrorModal(errorModal.value)
	error.setMinecraftAuthErrorModal(minecraftAuthErrorModal.value)
	error.setMinecraftRequiredModal(minecraftRequiredModal.value)

	setContentIncompatibilityWarningModal(incompatibilityWarningModal.value)
	setContentInstallModal(modInstallModal.value)
	setCfContentInstallModal(cfModInstallModal.value)
	setContentInstallModpackAlreadyInstalledModal(contentInstallModpackAlreadyInstalledModal.value)
	setModpackAlreadyInstalledModal(modpackAlreadyInstalledModal.value)
	setServerAddServerToInstanceModal(addServerToInstanceModal.value)
	setServerInstallToPlayModal(installToPlayModal.value)
	setServerUpdateToPlayModal(updateToPlayModal.value)
})

const sidebar = ref(null)
provideMinecraftAccounts(computed(() => sidebar.value?.minecraftAccounts ?? null))

useAppEvent('command', handleCommand, appEvents)
// Оформление инстанса от автора: установка сборки распаковывает папку modlex/ уже после появления
// инстанса в списке — после её завершения и при правках перечитываем оформление с диска
useAppEvent(
	'instance',
	(event) => {
		if (
			(event.event === 'created' || event.event === 'synced' || event.event === 'edited') &&
			hasInstanceCustomizationEntry(event.instance_id)
		) {
			refreshInstanceCustomization(event.instance_id)
		}
	},
	appEvents,
)
useAppEvent(
	'install_job',
	(job) => {
		if (job.status === 'succeeded' && job.instance_id) {
			refreshInstanceCustomization(job.instance_id)
			// иконка, приехавшая в сборке (modlex/icon.png), — только на стандартную иконку
			apply_customization_icon(job.instance_id, false).catch(() => {})
		}
	},
	appEvents,
)
useAppEvent('notification', handleLiveNotification, appEvents)

async function markLiveNotificationRead(notification) {
	try {
		await tauriApiClient.labrinth.notifications_v2.markAsRead(notification.id)
	} catch (error) {
		if (error instanceof ModrinthApiError && error.statusCode === 404) {
			console.warn(`notification ${notification.id} could not be marked as read`, error)
			return
		}
		throw error
	}
}

async function respondToServerInvite(notification, action) {
	const serverId = notification.body?.server_id
	if (typeof serverId !== 'string') {
		throw new Error('Missing server ID for invite notification.')
	}

	await tauriApiClient.request(`/servers/${serverId}/invites/${action}`, {
		api: 'archon',
		version: 1,
		method: 'POST',
	})
	await markLiveNotificationRead(notification)

	return serverId
}

async function acceptServerInviteNotification(notification) {
	try {
		const serverId = await respondToServerInvite(notification, 'accept')
		await router.push(`/hosting/manage/${encodeURIComponent(serverId)}`)
		queryClient.invalidateQueries({ queryKey: ['servers'] })
	} catch (error) {
		handleError(error)
	}
}

async function declineServerInviteNotification(notification) {
	try {
		await respondToServerInvite(notification, 'decline')
	} catch (error) {
		handleError(error)
	}
}

function openServerInviteInviterProfile(inviterName) {
	if (!inviterName) return
	void router.push(`/user/${encodeURIComponent(inviterName)}`)
}

async function handleLiveNotification(notification) {
	if (!liveNotificationsEnabled || !notification?.body || notification.read) return
	if (await sharedInstanceInviteHandler.value?.handleNotification(notification)) return

	if (notification.body.type === 'server_invite') {
		if (displayedServerInviteNotifications.has(notification.id)) return

		const generation = liveNotificationGeneration
		displayedServerInviteNotifications.add(notification.id)

		const serverName =
			typeof notification.body.server_name === 'string' ? notification.body.server_name : 'a server'
		const inviterId = notification.body.invited_by
		const invitedBy =
			typeof inviterId === 'string' ? await get_user(inviterId, 'bypass').catch(() => null) : null
		if (generation !== liveNotificationGeneration) return

		const popupNotification = addPopupNotification({
			contentType: 'toast',
			title: serverName,
			type: 'server-invite',
			actorName: invitedBy?.username ?? null,
			actorAvatarUrl: invitedBy?.avatar_url ?? null,
			entityName: serverName,
			autoCloseMs: null,
			onAccept: () => acceptServerInviteNotification(notification),
			onDecline: () => declineServerInviteNotification(notification),
			onOpenActor: () => openServerInviteInviterProfile(invitedBy?.username ?? null),
		})
		serverInvitePopupNotificationIds.add(popupNotification.id)
	}
}

function clearLiveNotifications() {
	liveNotificationGeneration++
	liveNotificationsEnabled = false
	for (const id of serverInvitePopupNotificationIds) {
		popupNotificationManager.removeNotification(id)
	}
	displayedServerInviteNotifications.clear()
	serverInvitePopupNotificationIds.clear()
	sharedInstanceInviteHandler.value?.clearNotifications()
}

async function handleCommand(e) {
	if (!e) return

	if (e.event === 'RunMRPack') {
		if (e.path.endsWith('.mrpack')) {
			const location = { type: 'fromFile', path: e.path }
			const preview = await install_get_modpack_preview(location).catch(handleError)
			if (preview?.unknownFile || preview?.externalFilesInModpack.length > 0) {
				const splitPath = e.path.split(/[\\/]/)
				const fileName = splitPath ? splitPath[splitPath.length - 1] : e.path
				unknownPackWarningModal.value?.show(
					() => install_create_modpack_instance(location).then(() => undefined),
					fileName,
					preview.externalFilesInModpack,
				)
			} else {
				await install_create_modpack_instance(location).catch(handleError)
			}
			trackEvent('InstanceCreate', {
				source: 'CreationModalFileDrop',
			})
		}
	} else if (e.event === 'LaunchInstance') {
		const instance = await getInstance(e.id).catch(handleError)
		if (!instance || instance.quarantined) return

		if (e.server) {
			await start_join_server(e.id, e.server).catch(handleError)
		} else if (e.singleplayer_world) {
			await start_join_singleplayer_world(e.id, e.singleplayer_world).catch(handleError)
		} else {
			await run(e.id).catch(handleError)
		}
	} else if (e.event === 'InstallSharedInstanceInvite') {
		await sharedInstanceInviteHandler.value?.installFromInviteId(e.invite_id)
	} else if (e.event === 'InstallServer') {
		await router.push(`/project/${e.id}`)
		await playServerProject(e.id).catch(handleError)
	} else if (e.event === 'InstallVersion') {
		const version = await get_version(e.id, 'must_revalidate').catch(handleError)
		if (version) {
			await contentInstall
				.install(version.project_id, version.id, null, 'URLConfirmModal', undefined, undefined, {
					showProjectInfo: true,
				})
				.catch(handleError)
		}
	} else {
		await contentInstall
			.install(e.id, null, null, 'URLConfirmModal', undefined, undefined, { showProjectInfo: true })
			.catch(handleError)
	}
}

const appUpdateDownload = {
	progress: appUpdateState.progress,
	version: ref(),
}
let unlistenUpdateDownload

const {
	metered,
	finishedDownloading,
	downloading,
	restarting,
	availableUpdate,
	updateSize,
	updatesEnabled,
} = appUpdateState
let delayedUpdatePopupTimeout = null

const updatePopupMessages = defineMessages({
	updateAvailable: {
		id: 'app.update-popup.title',
		defaultMessage: 'Update available',
	},
	downloadComplete: {
		id: 'app.update-popup.download-complete',
		defaultMessage: 'Download complete',
	},
	meteredBody: {
		id: 'app.update-popup.body.metered',
		defaultMessage: `ModLEX App v{version} is available now! Since you're on a metered network, we didn't automatically download it.`,
	},
	downloadedBody: {
		id: 'app.update-popup.body.download-complete',
		defaultMessage: `ModLEX App v{version} has finished downloading. Reload to update now, or automatically when you close ModLEX App.`,
	},
	linuxBody: {
		id: 'app.update-popup.body.linux',
		defaultMessage:
			'ModLEX App v{version} is available. Use your package manager to update for the latest features and fixes!',
	},
	reload: {
		id: 'app.update-popup.reload',
		defaultMessage: 'Reload to update',
	},
	download: {
		id: 'app.update-popup.download',
		defaultMessage: 'Download ({size})',
	},
	changelog: {
		id: 'app.update-popup.changelog',
		defaultMessage: 'Changelog',
	},
})

function clearDelayedUpdatePopup() {
	if (delayedUpdatePopupTimeout !== null) {
		clearTimeout(delayedUpdatePopupTimeout)
		delayedUpdatePopupTimeout = null
	}
}

function getCurrentUpdatePromptStage() {
	return finishedDownloading.value ? 'downloaded' : 'available'
}

function scheduleDelayedUpdatePopup() {
	clearDelayedUpdatePopup()

	const version = availableUpdate.value?.version
	if (!version) {
		return
	}

	const nextPopupTime = getNextAppUpdatePopupTime(version, getCurrentUpdatePromptStage())
	if (nextPopupTime === null) {
		return
	}

	const delay = nextPopupTime - Date.now()
	if (delay <= 0) {
		showDelayedUpdatePopup()
		return
	}

	delayedUpdatePopupTimeout = setTimeout(showDelayedUpdatePopup, Math.min(delay, 2_147_483_647))
}

function showDelayedUpdatePopup() {
	const update = availableUpdate.value
	if (!update) {
		return
	}

	const stage = getCurrentUpdatePromptStage()
	const nextPopupTime = getNextAppUpdatePopupTime(update.version, stage)
	if (nextPopupTime === null) {
		return
	}

	if (Date.now() < nextPopupTime) {
		scheduleDelayedUpdatePopup()
		return
	}

	if (metered.value && !finishedDownloading.value) {
		addPopupNotification({
			contentType: 'standard',
			title: formatMessage(updatePopupMessages.updateAvailable),
			text: formatMessage(updatePopupMessages.meteredBody, { version: update.version }),
			type: 'info',
			autoCloseMs: null,
			buttons: [
				{
					label: formatMessage(updatePopupMessages.download, {
						size: formatBytes(updateSize.value ?? 0),
					}),
					action: () => downloadAvailableAppUpdate(),
					color: 'brand',
				},
				{
					label: formatMessage(updatePopupMessages.changelog),
					action: () => openAppUpdateChangelog(),
					keepOpen: true,
				},
			],
		})
	} else if (finishedDownloading.value) {
		addPopupNotification({
			contentType: 'standard',
			title: formatMessage(updatePopupMessages.downloadComplete),
			text: formatMessage(updatePopupMessages.downloadedBody, {
				version: update.version,
			}),
			type: 'success',
			autoCloseMs: null,
			buttons: [
				{
					label: formatMessage(updatePopupMessages.reload),
					action: () => installAvailableAppUpdate(),
					color: 'brand',
				},
				{
					label: formatMessage(updatePopupMessages.changelog),
					action: () => openAppUpdateChangelog(),
					keepOpen: true,
				},
			],
		})
	} else {
		scheduleDelayedUpdatePopup()
		return
	}

	markAppUpdatePopupShown(update.version, stage)
}

async function checkUpdates() {
	if (!(await areUpdatesEnabled())) {
		console.log('Skipping update check as updates are disabled in this build or environment')
		updatesEnabled.value = false

		if (os.value === 'Linux' && !isDevEnvironment.value) {
			checkLinuxUpdates()
			setInterval(checkLinuxUpdates, 5 * 60 * 1000)
		}
		return
	}

	async function performCheck() {
		// ===== MODLEX: резервный канал, если настройки недоступны =====
		// getSettings() читает локальную БД — если её инициализация упала
		// (например, сломанная миграция), она недоступна вообще нигде в
		// приложении. Именно в этом случае обновление особенно нужно (оно может
		// содержать фикс), так что проверка не должна зависеть от рабочей БД —
		// иначе пользователь застревает: обновиться можно только руками.
		let channel = isBetaBuild.value ? 'beta' : 'stable'
		try {
			channel = (await getSettings()).modlex_update_channel ?? channel
		} catch (err) {
			console.warn('Не удалось прочитать канал обновлений, использую дефолт:', err)
		}
		// ===== END MODLEX =====
		const update = await checkUpdateChannel(channel)
		if (!update) {
			console.log('No update available')
			return
		}

		const isExistingUpdate = update.version === availableUpdate.value?.version

		if (isExistingUpdate) {
			console.log('Update is already known')
			scheduleDelayedUpdatePopup()
			return
		}

		appUpdateDownload.progress.value = 0
		finishedDownloading.value = false
		downloading.value = false
		updateSize.value = null
		availableUpdate.value = update

		console.log(`Update ${update.version} is available.`)

		metered.value = await isNetworkMetered()
		if (!metered.value) {
			console.log('Starting download of update')
			downloadUpdate(update)
		} else {
			console.log(`Metered connection detected, not auto-downloading update.`)
			markAppUpdateActionable(update.version)
			scheduleDelayedUpdatePopup()
		}

		getUpdateSize(update.rid).then((size) => (updateSize.value = size))
	}

	// Ретрай через 5 минут планируем всегда, даже если попытка упала — иначе
	// один неудачный check_update_channel (например, сеть на секунду моргнула)
	// молча убивал бы все последующие проверки до перезапуска приложения.
	await performCheck().catch((err) => {
		console.error('Проверка обновлений не удалась:', err)
	})
	setTimeout(
		() => {
			checkUpdates()
		},
		5 /* min */ * 60 /* sec */ * 1000 /* ms */,
	)
}

async function checkLinuxUpdates() {
	try {
		const [response, currentVersion] = await Promise.all([
			fetch('https://launcher-files.modrinth.com/updates.json'),
			getVersion(),
		])
		const updates = await response.json()
		const latestVersion = updates?.version

		if (latestVersion && latestVersion !== currentVersion) {
			markAppUpdateActionable(latestVersion)
			const nextPopupTime = getNextAppUpdatePopupTime(latestVersion)
			if (nextPopupTime !== null && Date.now() >= nextPopupTime) {
				addPopupNotification({
					contentType: 'standard',
					title: formatMessage(updatePopupMessages.updateAvailable),
					text: formatMessage(updatePopupMessages.linuxBody, { version: latestVersion }),
					type: 'info',
					autoCloseMs: null,
				})
				markAppUpdatePopupShown(latestVersion)
			}
		}
	} catch (e) {
		console.error('Failed to check for updates:', e)
	}
}

async function downloadAvailableUpdate() {
	return downloadUpdate(availableUpdate.value)
}

async function downloadUpdate(versionToDownload) {
	if (!versionToDownload) {
		handleError(formatMessage(messages.updateDownloadMissingVersion))
		return
	}

	if (downloading.value || appUpdateDownload.progress.value !== 0) {
		console.error(`Update ${versionToDownload.version} already downloading`)
		return
	}

	console.log(`Downloading update ${versionToDownload.version}`)
	downloading.value = true

	try {
		enqueueUpdateForInstallation(versionToDownload.rid)
			.then(() => {
				downloading.value = false
				finishedDownloading.value = true
				unlistenUpdateDownload?.()
				unlistenUpdateDownload = null
				console.log('Finished downloading!')
				markAppUpdateActionable(versionToDownload.version, 'downloaded')
				scheduleDelayedUpdatePopup()
			})
			.catch((e) => {
				downloading.value = false
				appUpdateDownload.progress.value = 0
				handleError(e)
			})
		unlistenUpdateDownload = await subscribeToDownloadProgress(
			appEvents,
			appUpdateDownload,
			versionToDownload.version,
		)
	} catch (e) {
		downloading.value = false
		appUpdateDownload.progress.value = 0
		handleError(e)
	}
}

async function installUpdate() {
	restarting.value = true

	try {
		await setRestartAfterPendingUpdate(true)
	} catch (e) {
		restarting.value = false
		handleError(e)
		return
	}
	setTimeout(async () => {
		await handleClose()
	}, 250)
}

// ===== MODLEX: канал обновлений — принудительная перепроверка + автоустановка
// (для переключения на бета-канал из настроек, без обычного ручного шага
// "Перезапустить и обновить") =====
async function recheckAndAutoInstallUpdate() {
	const channel = (await getSettings()).modlex_update_channel ?? 'stable'
	const update = await checkUpdateChannel(channel)
	if (!update) {
		console.log('No update available on channel', channel)
		return
	}

	appUpdateDownload.progress.value = 0
	finishedDownloading.value = false
	downloading.value = true
	updateSize.value = null
	availableUpdate.value = update

	try {
		await enqueueUpdateForInstallation(update.rid)
		downloading.value = false
		finishedDownloading.value = true
		markAppUpdateActionable(update.version, 'downloaded')
		await installUpdate()
	} catch (e) {
		downloading.value = false
		handleError(e)
	}
}
// ===== END MODLEX =====

setAppUpdateActions({
	download: downloadAvailableUpdate,
	install: installUpdate,
	changelog: () => openUrl('https://modrinth.com/news/changelog?filter=app'),
	recheckAndAutoInstall: recheckAndAutoInstallUpdate,
})

async function openModrinthProjectLinkInApp(parsed) {
	const { slug, pathSuffix, url } = parsed
	const loadToken = loading.begin()
	try {
		const { id } = await tauriApiClient.labrinth.projects_v2.check(slug)
		const query = mergeUrlQuery(route.query, url)
		await router.push({
			path: `/project/${id}${pathSuffix}`,
			query,
			hash: url.hash || undefined,
		})
	} catch (err) {
		if (err instanceof ModrinthApiError && err.statusCode === 404) {
			openUrl(url.href)
		} else {
			handleError(err)
		}
	} finally {
		loading.end(loadToken)
	}
}

function handleClick(e) {
	let target = e.target
	while (target != null) {
		if (target.matches('a')) {
			if (
				target.href &&
				['http://', 'https://', 'mailto:', 'tel:'].some((v) => target.href.startsWith(v)) &&
				!target.classList.contains('router-link-active') &&
				!target.href.startsWith('http://localhost') &&
				!target.href.startsWith('https://tauri.localhost') &&
				!target.href.startsWith('http://tauri.localhost')
			) {
				const userPath = parse_modrinth_user_link(target.href)
				const parsed = parseModrinthLink(target.href)
				if (userPath) {
					void router.push(userPath)
				} else if (target.target !== '_blank' && parsed) {
					void openModrinthProjectLinkInApp(parsed)
				} else {
					openUrl(target.href)
				}
			}
			e.preventDefault()
			break
		}
		target = target.parentElement
	}
}

function handleAuxClick(e) {
	// disables middle click -> new tab
	if (e.button === 1) {
		e.preventDefault()
		// instead do a left click
		const event = new MouseEvent('click', {
			view: window,
			bubbles: true,
			cancelable: true,
		})
		e.target.dispatchEvent(event)
	}
}

function handleContextMenu(event) {
	const target = event.target
	if (target instanceof Element) {
		if (target.closest('img, textarea, [contenteditable="true"]')) return
		const input = target.closest('input')
		if (
			input &&
			!['button', 'checkbox', 'radio', 'submit', 'reset', 'file', 'range'].includes(input.type)
		) {
			return
		}
	}

	const selection = window.getSelection()
	if (
		target instanceof Node &&
		selection &&
		!selection.isCollapsed &&
		selection.containsNode(target, true)
	) {
		return
	}

	event.preventDefault()
}

function openHideContextMenu(event, target) {
	hideMenuTarget.value = target
	hideContextMenu.value?.open(event, [
		{
			id: 'hide_sidebar_tab',
			label:
				target === 'servers'
					? 'Скрыть хостинг с боковой панели'
					: 'Скрыть скриншоты с боковой панели',
			icon: EyeOffIcon,
			action: () => {
				if (target === 'servers') {
					hideServersTab.value = true
					modlexHideServers.value = true
				} else {
					hideScreenshotsTab.value = true
					modlexHideScreenshotsTab.value = true
				}
				hideMenuTarget.value = null
			},
		},
	])
}

provideAppUpdateDownloadProgress(appUpdateDownload)
</script>

<template>
	<TooltipDirective />
	<SplashScreen v-if="!stateFailed" ref="splashScreen" data-tauri-drag-region />
	<div id="teleports"></div>
	<AccountSwitchOverlay :show="isSwitchingAccount" />
	<div
		v-if="stateInitialized"
		class="app-grid-layout relative"
		:class="{ 'disable-advanced-rendering': !appTheme.advancedRendering }"
	>
		<Transition name="fade">
			<div
				v-if="restarting"
				data-tauri-drag-region
				class="inset-0 fixed bg-black/80 backdrop-blur z-[200] flex items-center justify-center"
			>
				<span
					data-tauri-drag-region
					class="flex items-center gap-4 text-contrast font-semibold text-xl select-none cursor-default"
				>
					<RefreshCwIcon data-tauri-drag-region class="animate-spin w-6 h-6" />
					{{ formatMessage(messages.restarting) }}
				</span>
			</div>
		</Transition>
		<AppSettingsModal ref="appSettingsModal" />
		<NewUpdateModal ref="newUpdateModal" />
		<BetaChannelModal
			ref="betaGateModal"
			:blocking="betaGateBlocking"
			@approved="onBetaGateApproved"
		/>
		<Suspense>
			<ModrinthAccountRequiredModal ref="modrinthLoginModal" :request-auth="requestModrinthAuth" />
		</Suspense>
		<CreationFlowModal
			ref="installationModal"
			type="instance"
			show-snapshot-toggle
			:fetch-existing-instance-names="fetchExistingInstanceNames"
			:search-projects="searchProjects"
			:prepare-project-install="prepareCreationProjectInstall"
			:create-project-install="handleCreateAndInstall"
			:get-loader-manifest="getLoaderManifest"
			:randomize-instance-icon="randomizeCreationIcon"
			:customize-instance-icon="customizeCreationIcon"
			@create="handleCreate"
			@browse-modpacks="handleBrowseModpacks"
		/>
		<IconEditorModal
			ref="creationIconEditorModal"
			:config="creationGeneratedIcon?.config"
			@saved="onCreationIconSaved"
		/>
		<UnknownPackWarningModal ref="unknownPackWarningModal" />
		<!-- ===== MODLEX: обои на весь layout (нужно, чтобы левая панель/верхняя полоска могли быть стеклом) ===== -->
		<div
			v-if="modlexGlobalBackgroundPath"
			class="modlex-wallpaper-root pointer-events-none absolute inset-0 z-0 overflow-hidden"
			:style="modlexWallpaperRootStyle"
		>
			<div
				class="absolute rounded-tl-[--radius-xl]"
				style="
					left: var(--left-bar-width);
					top: var(--top-bar-height);
					right: 0;
					bottom: 0;
					background: var(--color-bg);
				"
			></div>
			<div class="absolute overflow-hidden" :style="modlexWallpaperBoxStyle">
				<HtmlWallpaper
					v-if="modlexGlobalBackgroundIsHtml"
					:src="modlexGlobalBackgroundPreviewUrl ?? ''"
					:animated="modlexGlobalBackgroundAnimated"
					:blur-px="modlexGlobalBackgroundBlurPx"
					:accent-color="modlexEffectiveAccent"
					:volume="modlexGlobalBackgroundVolume"
					@palette="modlexHtmlWallpaperPalette = $event"
					@ready="markWallpaperReady"
					@layout="modlexWallpaperLayoutHint = sanitizeWallpaperLayout($event)"
				/>
				<video
					v-else-if="modlexGlobalBackgroundIsVideo"
					:key="modlexGlobalBackgroundAnimated ? 'bg-play' : 'bg-still'"
					ref="modlexBgVideoRef"
					:src="modlexBgVideoSrc"
					:autoplay="modlexGlobalBackgroundAnimated"
					:loop="modlexGlobalBackgroundAnimated && !modlexBgTrimActive"
					muted
					playsinline
					class="h-full w-full object-cover"
					:style="{ filter: `blur(${modlexGlobalBackgroundBlurPx}px)` }"
					@play="modlexOnBgVideoPlay"
					@loadeddata="markWallpaperReady"
					@error="markWallpaperReady"
				/>
				<GifCanvas
					v-else-if="modlexGifCanvasMode"
					:url="modlexGlobalBackgroundPreviewUrl"
					:playing="modlexGlobalBackgroundAnimated"
					:start="modlexGlobalBackgroundTrimStart"
					:end="modlexGlobalBackgroundTrimEnd"
					:still-at="modlexGlobalBackgroundFreezeAt"
					:style="{ filter: `blur(${modlexGlobalBackgroundBlurPx}px)` }"
					@failed="modlexGifDecodeFailed = true"
					@ready="markWallpaperReady"
				/>
				<template v-else>
					<img
						v-show="!modlexGlobalBackgroundGifFrozen"
						ref="modlexBgImageRef"
						:src="modlexGlobalBackgroundPreviewUrl"
						alt=""
						class="h-full w-full object-cover"
						:style="{ filter: `blur(${modlexGlobalBackgroundBlurPx}px)` }"
						@load="modlexOnBgImageLoad"
						@error="markWallpaperReady"
					/>
					<canvas
						v-if="modlexGlobalBackgroundIsGif"
						v-show="modlexGlobalBackgroundGifFrozen"
						ref="modlexBgCanvasRef"
						class="h-full w-full object-cover"
						:style="{ filter: `blur(${modlexGlobalBackgroundBlurPx}px)` }"
					></canvas>
				</template>
			</div>
			<!-- Внутренний угол скруглённого контента: в режиме стекла вырез между панелями иначе
			     показывает голые обои, а не такое же стекло, как панели -->
			<div v-if="modlexNavGlassEnabled" class="absolute" :style="modlexGlassCornerStyle"></div>
		</div>
		<!-- ===== /MODLEX ===== -->
		<div
			class="app-grid-navbar bg-bg-raised flex flex-col p-[0.5rem] pt-0 gap-[0.25rem] w-[--left-bar-width]"
			:style="modlexNavGlassStyle"
		>
			<NavButton
				v-tooltip.right="formatMessage(messages.home)"
				to="/"
				:is-primary="(route) => route.path === '/'"
				:is-subpage="
					() =>
						route.path.startsWith('/instance') ||
						((route.path.startsWith('/browse') || route.path.startsWith('/project')) &&
							route.query.i)
				"
			>
				<PlayIcon class="ml-0.5" />
			</NavButton>
			<NavButton
				v-tooltip.right="formatMessage(commonMessages.discoverContentLabel)"
				to="/browse/modpack"
				:is-primary="() => route.path.startsWith('/browse') && !route.query.i && !route.query.sid"
				:is-subpage="
					(route) => route.path.startsWith('/project') && !route.query.i && !route.query.sid
				"
			>
				<CompassIcon />
			</NavButton>
			<NavButton
				v-if="appSettings.showSkinSelectorInSidebar"
				v-tooltip.right="formatMessage(appMessages.skinSelectorLabel)"
				to="/skins"
			>
				<ShirtIcon />
			</NavButton>
			<!--
			<NavButton v-if="!hideMusicTab && musicFeatureEnabled" v-tooltip.right="'Музыка'" to="/music">
				<AudioIcon />
			</NavButton>
			-->
			<NavButton
				v-if="globalSyncedOptionsQuery.data.value?.screenshots && !hideScreenshotsTab"
				v-tooltip.right="formatMessage(messages.screenshots)"
				to="/screenshots"
				@contextmenu.prevent="openHideContextMenu($event, 'screenshots')"
			>
				<ImageIcon />
			</NavButton>
			<NavButton
				v-if="!hideServersTab"
				v-tooltip.right="formatMessage(messages.modrinthHosting)"
				to="/hosting/manage"
				:is-primary="(r) => r.path === '/hosting/manage' || r.path === '/hosting/manage/'"
				:is-subpage="
					(r) =>
						(r.path.startsWith('/hosting/manage/') && r.path !== '/hosting/manage/') ||
						((r.path.startsWith('/browse') || r.path.startsWith('/project')) && r.query.sid)
				"
				@contextmenu.prevent="openHideContextMenu($event, 'servers')"
			>
				<ServerStackIcon />
			</NavButton>
			<suspense>
				<QuickInstanceSwitcher>
					<NavButton
						v-tooltip.right="formatMessage(messages.createNewInstance)"
						:to="() => installationModal?.show()"
						:disabled="offline"
					>
						<PlusIcon />
					</NavButton>
				</QuickInstanceSwitcher>
			</suspense>
			<NavButton
				v-tooltip.right="formatMessage(commonMessages.settingsLabel)"
				:to="settingsActions.openSettings"
			>
				<SettingsIcon />
			</NavButton>
			<IconButton
				v-if="credentials === undefined"
				v-tooltip.right="profileButtonTooltip"
				type="quiet"
				size="xl"
				disabled
				class="pointer-events-none"
				:label="formatMessage(messages.loadingProfile)"
			>
				<SpinnerIcon class="animate-spin" />
			</IconButton>
			<TeleportOverflowMenu
				v-else-if="credentials?.user"
				v-tooltip.right="profileButtonTooltip"
				type="quiet"
				size="xl"
				:label="formatMessage(messages.modrinthAccount)"
				:options="modrinthAccountMenuOptions"
				placement="right-end"
				:distance="4"
				class="brightness-100 hover:!brightness-100 focus-visible:!brightness-100"
			>
				<Avatar
					:src="credentials?.user?.avatar_url"
					alt=""
					size="32px"
					circle
					no-shadow
					class="pointer-events-none !size-8"
				/>
				<template
					v-for="account in accountSwitcherAccounts"
					:key="account.user_id"
					#[account.optionId]
				>
					<Avatar :src="account.user.avatar_url" size="1.25rem" aria-hidden="true" circle />
					{{ account.user.username }}
					<UserRoleIcon :role="account.user.role" />
				</template>
			</TeleportOverflowMenu>
			<TeleportOverflowMenu
				v-else-if="accountSwitcherAccounts.length > 0"
				v-tooltip.right="profileButtonTooltip"
				type="quiet"
				size="xl"
				:label="formatMessage(messages.signInToModrinthAccount)"
				:options="accountSwitcherOptions"
				placement="right-end"
				:distance="4"
			>
				<LogInIcon class="!text-brand" />
				<template
					v-for="account in accountSwitcherAccounts"
					:key="account.user_id"
					#[account.optionId]
				>
					<Avatar :src="account.user.avatar_url" size="1.25rem" aria-hidden="true" circle />
					{{ account.user.username }}
					<UserRoleIcon :role="account.user.role" />
				</template>
			</TeleportOverflowMenu>
			<NavButton v-else v-tooltip.right="profileButtonTooltip" :to="() => requestSignIn()">
				<LogInIcon class="text-brand" />
			</NavButton>
		</div>
		<AppTitleBar
			:can-navigate-back="canNavigateBack"
			:can-navigate-forward="canNavigateForward"
			:show-sidebar-toggle="!forceSidebar && appSettings.toggleSidebar && !modlexHideRightSidebar"
			:sidebar-toggled="sidebarToggled"
			:beta-badge="isBetaBuild"
			@toggle-sidebar="sidebarToggled = !sidebarToggled"
		/>
	</div>
	<div
		v-if="stateInitialized"
		class="app-contents"
		:class="{
			'sidebar-enabled': sidebarVisible && !modlexHideRightSidebar,
			'modlex-wallpaper-active': !!modlexGlobalBackgroundPath,
			'disable-advanced-rendering': !appTheme.advancedRendering,
		}"
		:style="{ '--right-bar-width': sidebarReservesSpace ? `${APP_SIDEBAR_WIDTH}px` : '0px' }"
	>
		<div class="app-viewport flex-grow router-view">
			<SurveyPopup />
			<div
				class="loading-indicator-container h-8 fixed z-50 pointer-events-none"
				:style="{
					top: 'calc(var(--top-bar-height))',
					left: 'calc(var(--left-bar-width))',
					width: 'calc(100% - var(--left-bar-width) - var(--right-bar-width))',
				}"
			>
				<LoadingBar position="absolute" />
			</div>
			<div
				v-if="appSettings.featureFlags.page_path"
				class="absolute bottom-0 left-0 m-2 bg-tooltip-bg text-tooltip-text font-semibold rounded-full px-2 py-1 text-xs z-50"
			>
				{{ route.fullPath }}
			</div>
			<div
				id="background-teleport-target"
				class="absolute h-full -z-10 rounded-tl-[--radius-xl] overflow-hidden"
				:style="{
					width: 'calc(100% - var(--right-bar-width))',
				}"
			></div>
			<Admonition
				v-if="criticalErrorMessage"
				type="critical"
				:header="criticalErrorMessage.header"
				class="m-6 mb-0"
			>
				<div
					class="markdown-body text-primary"
					v-html="renderString(criticalErrorMessage.body ?? '')"
				></div>
			</Admonition>
			<Admonition
				v-if="authUnreachable && modlexNotifyAuthUnreachable && !authUnreachableDismissed"
				type="warning"
				:header="formatMessage(messages.authUnreachableHeader)"
				class="m-6 mb-0"
				dismissible
				@dismiss="authUnreachableDismissed = true"
			>
				{{ formatMessage(messages.authUnreachableBody) }}
			</Admonition>
			<HostingUpdateRequired v-if="hostingUpdateRequired" />
			<RouterView v-else v-slot="{ Component }">
				<template v-if="Component">
					<Suspense @pending="onSuspensePending" @resolve="onSuspenseResolve">
						<component :is="Component"></component>
					</Suspense>
				</template>
			</RouterView>
		</div>
		<AppSidebar
			ref="sidebar"
			:credentials="credentials"
			:has-plus="hasPlus"
			:visible="sidebarVisible"
			:peek-mode="sidebarPeekMode"
			:fully-hidden="sidebarFullyHideMode"
			:glass="modlexFloatingGlassEffect"
			:request-sign-in="() => requestSignIn()"
			@create-instance="installationModal?.show()"
			@login-modrinth="signIn"
		/>
		<FloatingAccountWidget v-if="sidebarFullyHideMode" />
	</div>
	<ModlexAiAgent v-if="!modlexHideAiAgent" />
	<I18nDebugPanel />
	<NotificationPanel :has-sidebar="sidebarReservesSpace" />
	<PopupNotificationPanel :has-sidebar="sidebarReservesSpace" />
	<ErrorModal ref="errorModal" />
	<MinecraftAuthErrorModal ref="minecraftAuthErrorModal" />
	<MinecraftRequiredModal ref="minecraftRequiredModal" />
	<ContentInstallModal
		ref="modInstallModal"
		:instances="contentInstallInstances"
		:compatible-loaders="contentInstallLoaders"
		:game-versions="contentInstallGameVersions"
		:loading="contentInstallLoading"
		:default-tab="contentInstallDefaultTab"
		:preferred-loader="contentInstallPreferredLoader"
		:preferred-game-version="contentInstallPreferredGameVersion"
		:release-game-versions="contentInstallReleaseGameVersions"
		:project-info="contentInstallProjectInfo"
		:randomize-icon="randomizeCreationIcon"
		:customize-icon="customizeContentInstallIcon"
		@install="handleInstallToInstance"
		@create-and-install="handleCreateAndInstall"
		@navigate="handleContentInstallNavigate"
		@cancel="handleContentInstallCancel"
	/>
	<ContentInstallModal
		ref="cfModInstallModal"
		:instances="cfContentInstallInstances"
		:compatible-loaders="cfContentInstallLoaders"
		:game-versions="cfContentInstallGameVersions"
		:loading="cfContentInstallLoading"
		:default-tab="cfContentInstallDefaultTab"
		:project-info="cfContentInstallProjectInfo"
		@install="handleCfInstallToInstance"
		@create-and-install="handleCfCreateAndInstall"
		@navigate="handleCfContentInstallNavigate"
		@cancel="handleCfContentInstallCancel"
	/>
	<ModpackAlreadyInstalledModal
		ref="modpackAlreadyInstalledModal"
		@create-anyway="handleModpackDuplicateCreateAnyway"
		@go-to-instance="handleModpackDuplicateGoToInstance"
	/>
	<AddServerToInstanceModal ref="addServerToInstanceModal" />
	<ContentUpdaterModal
		ref="incompatibilityWarningModal"
		mode="incompatibility-warning"
		:versions="contentInstallIncompatibilityWarningVersions"
		:current-game-version="contentInstallIncompatibilityWarningCurrentGameVersion"
		:current-loader="contentInstallIncompatibilityWarningCurrentLoader"
		current-version-id=""
		:is-app="true"
		:project-type="contentInstallIncompatibilityWarningProjectType"
		:project-icon-url="contentInstallIncompatibilityWarningProjectIconUrl"
		:project-name="contentInstallIncompatibilityWarningProjectName"
		:warning="contentInstallIncompatibilityWarningMessage"
		:action-loading="contentInstallIncompatibilityWarningInstalling"
		@update="handleContentInstallIncompatibilityWarningInstall"
		@cancel="handleContentInstallIncompatibilityWarningCancel"
	/>
	<ModpackAlreadyInstalledModal
		ref="contentInstallModpackAlreadyInstalledModal"
		@create-anyway="handleContentInstallModpackDuplicateCreateAnyway"
		@go-to-instance="handleContentInstallModpackDuplicateGoToInstance"
	/>
	<SharedInstanceInviteHandler ref="sharedInstanceInviteHandler" />
	<InstallToPlayModal ref="installToPlayModal" :show-external-warnings="false" />
	<UpdateToPlayModal ref="updateToPlayModal" :show-external-warnings="false" />
	<ContextMenu ref="hideContextMenu" />
	<template v-if="stateInitialized && newYearActive">
		<NewYearVignette v-if="newYearDecorEnabled" />
		<NewYearSnow v-if="newYearSnowEnabled" />
		<NewYearGreetingModal />
	</template>
</template>

<style lang="scss" scoped>
.app-grid-layout,
.app-contents {
	--top-bar-height: 3rem;
	--left-bar-width: 4rem;
	--right-bar-width: 300px;
}

.app-grid-layout {
	display: grid;
	grid-template: 'status status' 'nav dummy';
	grid-template-columns: auto 1fr;
	grid-template-rows: auto minmax(0, 1fr);
	position: relative;
	//z-index: 0;
	background-color: var(--color-raised-bg);
	height: 100vh;
}

.app-grid-navbar {
	grid-area: nav;
	min-height: 0;
	position: relative;
	z-index: 2;

	> :deep(*) {
		flex-shrink: 0;
	}
}

[data-tauri-drag-region-exclude] {
	-webkit-app-region: no-drag;
}

.app-contents {
	position: absolute;
	z-index: 1;
	left: var(--left-bar-width);
	top: var(--top-bar-height);
	right: 0;
	bottom: 0;
	height: calc(100vh - var(--top-bar-height));
	background-color: var(--color-bg);
	border-top-left-radius: var(--radius-xl);
	display: grid;
	grid-template-columns: 1fr 0px;
	// transition: grid-template-columns 0.4s ease-in-out;

	&.sidebar-enabled {
		grid-template-columns: 1fr 300px;
	}
	// Обои рисуются слоем ниже (.modlex-wallpaper-root), свой сплошной фон мешал бы им
	&.modlex-wallpaper-active {
		background-color: transparent;
	}
	// Анимация для новостей
	.news-enter-active {
		transition: all 0.3s ease-out;
	}

	.news-enter-from {
		opacity: 0;
		transform: translateY(-10px);
	}
}

.loading-indicator-container {
	border-top-left-radius: var(--radius-xl);
	overflow: hidden;
}

.disable-advanced-rendering {
	&.app-contents::before {
		box-shadow: none;
	}

	*,
	:deep(*) {
		box-shadow: none !important;
		--tw-drop-shadow:;
	}
}

.app-viewport {
	flex-grow: 1;
	height: 100%;
	overflow: auto;
	overflow-x: hidden;
	scrollbar-gutter: stable;
}

.app-contents::before {
	z-index: 30;
	content: '';
	position: fixed;
	left: var(--left-bar-width);
	top: var(--top-bar-height);
	right: calc(-1 * var(--left-bar-width));
	bottom: calc(-1 * var(--left-bar-width));
	border-radius: var(--radius-xl);
	box-shadow: 1px 1px 15px rgba(0, 0, 0, 0.1) inset;
	border-color: var(--surface-5);
	border-width: 1px;
	border-style: solid;
	pointer-events: none;
}

@media (prefers-reduced-motion: no-preference) {
	.nav-button-animated-enter-active {
		transition: all 0.5s cubic-bezier(0.15, 1.4, 0.64, 0.96);
	}

	.nav-button-animated-leave-active {
		transition: all 0.25s ease;
	}

	.nav-button-animated-enter-active {
		position: relative;
	}

	.nav-button-animated-enter-active::before {
		content: '';
		inset: 0;
		border-radius: 100vw;
		background-color: var(--color-brand-highlight);
		position: absolute;
		animation: pop 0.5s ease-in forwards;
		opacity: 0;
	}

	@keyframes pop {
		0% {
			scale: 0.5;
		}
		50% {
			opacity: 0.5;
		}
		100% {
			scale: 1.5;
		}
	}

	.nav-button-animated-enter-from {
		scale: 0.5;
		translate: -2rem 0;
		opacity: 0;
	}

	.nav-button-animated-leave-to {
		scale: 0.75;
		opacity: 0;
	}

	.fade-enter-active {
		transition: 0.25s ease-in-out;
	}

	.fade-enter-from {
		opacity: 0;
	}
}
</style>
<style>
.os-theme-dark,
.os-theme-light {
	--os-handle-bg: var(--color-scrollbar) !important;
	--os-handle-bg-hover: var(--color-scrollbar) !important;
	--os-handle-bg-active: var(--color-scrollbar) !important;
}

.windows {
	.fake-appbar {
		height: 2.5rem !important;
	}

	.info-card {
		right: 22rem;
	}

	.profile-card {
		right: 8rem;
	}
}

/* ===== MODLEX: двойная обводка (расширенная кастомизация цвета) =====
   Добавляет доп. кольцо поверх стандартных border/divider-цветов, не влияя
   на layout (box-shadow вместо border). Ограничено элементами с ЛИТЕРАЛЬНЫМ
   классом border/border-2/4/8 (обводка со всех 4 сторон) — иначе кольцо
   рисуется и на элементах вроде TabbedModal.vue, у которых border-divider
   стоит рядом с border-0 + border-r-[1px] (только ОДНА сторона), и получается
   лишний прямоугольник-"хитбокс" вокруг всей панели. Круглые/пилюльные
   элементы (кнопки бокового меню, аватарки) тоже исключены — двойное кольцо
   на rounded-full даёт не обводку, а сплошной ободок-кляксу. Включается
   тумблером в настройках — см. modlex-settings.ts::applyDoubleBorder. */
:root[data-modlex-double-border]
	:is([class~='border'], [class~='border-2'], [class~='border-4'], [class~='border-8']):is(
		[class*='border-surface-4'],
		[class*='border-surface-5'],
		[class*='border-divider']
	):not([class*='rounded-full']):not([class*='border-0']) {
	box-shadow:
		inset 0 0 0 1px var(--modlex-border-inner-color, #fff),
		0 0 0 1px var(--modlex-border-outer-color, #000);
}

/* Та же обводка — для иконок (по одному правилу на весь документ вместо
   тысяч селекторов, за счёт каскада на svg). */
:root[data-modlex-double-border] svg {
	filter: drop-shadow(0 0 1px var(--modlex-border-outer-color, #000));
}

/* Цвет иконок (настройка «Иконки») — на все нейтральные иконки интерфейса. Иконки с
   собственным цветом (класс text-*) и иконки внутри залитых цветных кнопок не трогаем —
   у них цвет задаёт контекст. */
:root[data-modlex-icon-color]
	:is(
		.app-grid-navbar,
		.app-grid-statusbar,
		.app-sidebar,
		.modal-body,
		.modlex-ai-agent,
		.app-viewport
	)
	svg:not([class*='text-']):not(
		:where(
			.bg-brand *,
			.bg-brand-highlight *,
			.bg-red *,
			.bg-green *,
			.bg-blue *,
			.bg-orange *,
			.bg-purple *,
			[class*='colored'] *
		)
	) {
	color: var(--modlex-icon-color);
}

/* Обводка текста — отдельная настройка (свой тумблер и цвет), не привязана
   к двойной обводке карточек. См. modlex-settings.ts::applyTextOutline. */
:root[data-modlex-text-outline] body {
	text-shadow:
		-1px -1px 0 var(--modlex-text-outline-color, #000),
		1px -1px 0 var(--modlex-text-outline-color, #000),
		-1px 1px 0 var(--modlex-text-outline-color, #000),
		1px 1px 0 var(--modlex-text-outline-color, #000);
}
/* ===== END MODLEX ===== */
</style>
