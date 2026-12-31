/**
 * All theseus API calls return serialized values (both return values and errors);
 * So, for example, addDefaultInstance creates a blank instance object, where the Rust struct is serialized,
 *  and deserialized into a usable JS object.
 */
import { queryOptions } from '@tanstack/vue-query'
import { invoke } from '@tauri-apps/api/core'

import type { FeatureFlag } from '@/composables/use-app-settings.ts'
import type { ColorTheme } from '@/composables/use-theme.ts'
import type { Hooks, MemorySettings, WindowSize } from '@/helpers/types'

// Settings object
/*

Settings {
    "memory": MemorySettings,
    "game_resolution": [int int],
    "custom_java_args": [String ...],
    "custom_env_args" : [(string, string) ... ]>,
    "java_globals": Hash of (string, Path),
    "default_user": Uuid string (can be null),
    "hooks": Hooks,
    "max_concurrent_downloads": uint,
    "version": u32,
    "collapsed_navigation": bool,
}

Memorysettings {
    "min": u32, can be null,
    "max": u32,
}

*/

export type AppSettings = {
	max_concurrent_downloads: number
	max_concurrent_writes: number

	theme: ColorTheme
	locale: string
	default_page: 'Home' | 'Library'
	collapsed_navigation: boolean
	hide_nametag_skins_page: boolean
	advanced_rendering: boolean
	native_decorations: boolean
	toggle_sidebar: boolean
	sync_theme_across_devices: boolean
	sync_behavior_across_devices: boolean
	sync_features_across_devices: boolean
	show_files_tab_in_instances: boolean
	show_worlds_tab_in_instances: boolean
	show_screenshots_tab_in_instances: boolean
	show_skin_selector_in_sidebar: boolean

	telemetry: boolean
	discord_rpc: boolean
	personalized_ads: boolean

	extra_launch_args: string[]
	custom_env_vars: [string, string][]
	memory: MemorySettings
	force_fullscreen: boolean
	game_resolution: WindowSize
	hide_on_process_start: boolean
	show_jump_in: boolean
	always_show_copy_details: boolean
	hide_installed_modpacks: boolean
	advanced_filters_collapsed: boolean
	dismissed_photosensitivity_filter_warning: boolean
	friends_active_collapsed: boolean
	friends_online_collapsed: boolean
	friends_offline_collapsed: boolean
	friends_pending_collapsed: boolean
	refocus_on_game_close: boolean
	compact_instance_cards: boolean
	show_play_time: boolean
	warn_on_unknown_modpacks: boolean
	skip_non_essential_warnings: boolean
	hooks: Hooks

	custom_dir?: string | null
	prev_custom_dir?: string | null
	migrated: boolean

	developer_mode: boolean
	feature_flags: Record<FeatureFlag, boolean>

	skipped_update: string | null
	pending_update_toast_for_version: string | null
	auto_download_updates: boolean | null

	// ===== MODLEX: собственные поля настроек (музыка, бета-канал, Discord RPC,
	// ИИ-агент) — единственный источник конфликтов при апстрим-мерже этого
	// типа: новое upstream-поле в Settings просто встанет рядом, а не заменит
	// что-то из этого блока. =====
	modlex_vk_token?: string | null
	modlex_vk_user_id?: number | null
	modlex_soundcloud_enabled: boolean
	modlex_local_music_path?: string | null
	modlex_music_default_source: 'vk' | 'soundcloud' | 'local'
	modlex_playlists: ModlexPlaylist[]

	modlex_update_channel: 'stable' | 'beta'
	modlex_tester_id?: string | null
	modlex_channel_sync_done?: boolean

	modlex_discord_message?: string | null
	modlex_discord_idle_message?: string | null

	modlex_ai_api_key?: string | null
	modlex_ai_model: string
	/** "auto" (обычная цепочка фолбэков) | "groq" | "zai" | "cloudflare" —
	 * форсирует конкретного провайдера в обход остальных, для теста/отладки. */
	modlex_ai_provider: string
	/** "Не спрашивать" — Confirm-tier действия (установка/удаление модов и
	 * т.п.) выполняются сразу, без карточки подтверждения. */
	modlex_ai_auto_confirm: boolean
	/** Лимит автоматических шагов агента за один ход. 0 = дефолт бэкенда. */
	modlex_ai_max_hops: number
	/** Экспериментально: на некоторых версиях (1.16.5 подтверждена) ванильный
	 * клиент блокирует Multiplayer для offline-аккаунта, если во время запуска
	 * доступен интернет — этот флаг подсовывает JVM инстанса мёртвый локальный
	 * прокси для http(s)-трафика, не трогая реальную сеть ОС и мультиплеерный
	 * протокол игры (тот работает через сырые TCP-сокеты, а не HTTP). */
	modlex_experimental_offline_multiplayer_fix: boolean
	/** Откуда автоматически скачивать Java: "auto" | "adoptium" | "zulu" |
	 * "microsoft". Нужно там, где CDN Azul недоступен без VPN. */
	modlex_java_download_source: string

	/** Локальный закэшированный путь к файлу глобального фона лаунчера
	 * (картинка/GIF/видео, без ресайза). `null`/пусто — фон не задан. */
	modlex_global_background_path?: string | null
	/** 0.0-1.0 */
	modlex_global_background_opacity: number
	/** px, CSS `filter: blur()` */
	modlex_global_background_blur_px: number
	/** Мастер-тумблер анимации (для слабых устройств) */
	modlex_global_background_animated: boolean

	/** Фоновый режим после закрытия окна (трей). */
	modlex_background_enabled: boolean
	/** Автозапуск в фоне при включении ПК. */
	modlex_autostart_enabled: boolean
	/** Фоновое скачивание обновлений (установка при выходе/запуске). */
	modlex_background_auto_update: boolean
	// ===== END MODLEX =====

	version: number
}

export type ModlexTrackSource = 'local' | 'soundcloud' | 'vk' | 'radio'

export type ModlexTrackRef = {
	source: ModlexTrackSource
	ref: string
	title: string
	artist: string
	duration: number
}

export type ModlexPlaylist = {
	name: string
	tracks: ModlexTrackRef[]
}

export type ModlexLocalMusicFile = {
	path: string
	file_name: string
}

export async function modlexListLocalMusicFiles(folder: string): Promise<ModlexLocalMusicFile[]> {
	return await invoke('plugin:settings|modlex_list_local_music_files', { folder })
}

export const appSettingsKeys = {
	all: ['app-settings'] as const,
	update: ['app-settings', 'update'] as const,
}

export function appSettingsQueryOptions() {
	return queryOptions({
		queryKey: appSettingsKeys.all,
		queryFn: get,
		staleTime: 0,
	})
}

export function serializeEnvVars(vars: [string, string][] | undefined | null): string {
	return (vars ?? []).map(([key, value]) => `${key}=${value}`).join(' ')
}

export function parseEnvVars(input: string | undefined | null): [string, string][] {
	if (!input?.trim()) {
		return []
	}

	const vars: [string, string][] = []
	for (const entry of input.trim().split(/\s+/)) {
		const separator = entry.indexOf('=')
		if (separator <= 0) {
			continue
		}
		vars.push([entry.slice(0, separator), entry.slice(separator + 1)])
	}
	return vars
}

// Get full settings object
export async function get() {
	return (await invoke('plugin:settings|settings_get')) as AppSettings
}

// Set full settings object
export async function set(settings: AppSettings) {
	return await invoke('plugin:settings|settings_set', { settings })
}

export async function cancel_directory_change(): Promise<void> {
	return await invoke('plugin:settings|cancel_directory_change')
}

export async function modlexCanWriteHostsFile(): Promise<boolean> {
	return await invoke('plugin:settings|modlex_can_write_hosts_file')
}

export async function modlexRestoreHostsFile(): Promise<boolean> {
	return await invoke('plugin:settings|modlex_restore_hosts_file')
}

export async function modlexCacheGlobalBackground(path: string): Promise<string> {
	return await invoke('plugin:settings|modlex_cache_global_background', { path })
}

export async function modlexRemoveCachedGlobalBackground(cachedPath: string): Promise<void> {
	return await invoke('plugin:settings|modlex_remove_cached_global_background', {
		cachedPath,
	})
}
