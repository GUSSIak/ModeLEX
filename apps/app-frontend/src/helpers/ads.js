// ModLEX: встроенная реклама выпилена (GVC-1.3.5, plugin:ads из Rust удалён),
// но шелл апстрима 0.22 всё ещё импортирует эти хелперы. Заглушки-нули,
// чтобы не тащить рекламный плагин обратно.

export async function init_ads_window() {}

export async function take_ads_window_hold() {}

export async function release_ads_window_hold() {}

export async function hide_ads_window() {}

export async function should_show_ads_consent_popup() {
	return false
}

export async function perform_ads_consent_action() {}

export async function open_ads_consent_preferences() {}

export async function record_ads_click() {}

export async function open_ads_link() {}

// troubleshooting-settings.vue умеет в null (ветка «реклама не загружена»)
export async function get_ads_debug_state() {
	return null
}
