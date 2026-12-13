import { defineMessages } from '@modrinth/ui'

export const modlexSettingsMessages = defineMessages({
	searchPlaceholder: {
		id: 'app.modlex.search-placeholder',
		defaultMessage: 'Search: theme, wallpaper, CurseForge, Discord…',
	},
	hideSearch: { id: 'app.modlex.hide-search', defaultMessage: 'Hide search' },
	search: { id: 'app.modlex.search', defaultMessage: 'Search' },
	noResults: {
		id: 'app.modlex.no-results',
		defaultMessage:
			'No results for “{query}”. Try another word, such as theme, wallpaper or buttons.',
	},
	appearance: { id: 'app.modlex.appearance', defaultMessage: 'Appearance' },
	hideServers: { id: 'app.modlex.hide-servers', defaultMessage: 'Hide Servers tab' },
	hideServersDescription: {
		id: 'app.modlex.hide-servers-description',
		defaultMessage: 'Remove the servers button from navigation.',
	},
	hideSync: { id: 'app.modlex.hide-sync', defaultMessage: 'Hide Modrinth sync' },
	hideSyncDescription: {
		id: 'app.modlex.hide-sync-description',
		defaultMessage: 'Remove the Modrinth sync menu from the library toolbar.',
	},
	wolf: { id: 'app.modlex.wolf', defaultMessage: 'Show Wolfie in the title bar' },
	wolfDescription: {
		id: 'app.modlex.wolf-description',
		defaultMessage: 'Off by default: only the ModLEX app wordmark is shown.',
	},
	hideAi: { id: 'app.modlex.hide-ai', defaultMessage: 'Hide AI assistant' },
	hideAiDescription: {
		id: 'app.modlex.hide-ai-description',
		defaultMessage: 'Remove the floating AI assistant button in the bottom right corner.',
	},
	hideFriends: { id: 'app.modlex.hide-friends', defaultMessage: 'Hide Friends' },
	hideFriendsDescription: {
		id: 'app.modlex.hide-friends-description',
		defaultMessage: 'Remove the friends list from the sidebar.',
	},
	hideSidebar: { id: 'app.modlex.hide-sidebar', defaultMessage: 'Hide right sidebar' },
	hideSidebarDescription: {
		id: 'app.modlex.hide-sidebar-description',
		defaultMessage:
			'Replace the account, friends and news panel with a compact account widget. On browse pages, the sidebar collapses to a narrow strip and reveals category filters on hover.',
	},
	hideWidget: { id: 'app.modlex.hide-widget', defaultMessage: 'Auto-hide account widget' },
	hideWidgetDescription: {
		id: 'app.modlex.hide-widget-description',
		defaultMessage: 'Collapse the account widget at the right edge and reveal it on hover.',
	},
	glass: { id: 'app.modlex.glass', defaultMessage: 'Glass effect' },
	glassDescription: {
		id: 'app.modlex.glass-description',
		defaultMessage:
			'Use a translucent blurred background for the account widget and collapsed sidebar.',
	},
	navGlass: { id: 'app.modlex.nav-glass', defaultMessage: 'Glass navigation and title bar' },
	navGlassDescription: {
		id: 'app.modlex.nav-glass-description',
		defaultMessage: 'The effect is most visible with a custom launcher background.',
	},
	panelOpacity: { id: 'app.modlex.panel-opacity', defaultMessage: 'Panel opacity' },
	panelBlur: { id: 'app.modlex.panel-blur', defaultMessage: 'Panel background blur' },
	classic: { id: 'app.modlex.classic', defaultMessage: 'Classic settings design' },
	classicDescription: {
		id: 'app.modlex.classic-description',
		defaultMessage: 'Use the settings design from before the Modrinth codebase update.',
	},
})
