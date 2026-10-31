<script setup lang="ts">
import { EyeIcon, EyeOffIcon, PlayIcon, PlusIcon } from '@modrinth/assets'
import { Button, ContextMenu, defineMessages, injectNotificationManager, useVIntl } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import dayjs from 'dayjs'
import { computed, inject, ref } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

import LibrarySection from '@/components/ui/library/index.vue'
import { libraryScrollTop } from '@/components/ui/library/view-state'
import WelcomeScreen from '@/components/ui/WelcomeScreen.vue'
import RecentWorldsList from '@/components/ui/world/RecentWorldsList.vue'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import {
	homeHiddenInstanceIds,
	showInstanceOnHome,
} from '@/helpers/modlex-home-hidden-instances'
import { modlexHomeShowJumpInEff, modlexHomeShowLibraryEff } from '@/helpers/modlex-settings'
import { traceStartupStep } from '@/helpers/startup-debug'
import { instanceListQueryOptions } from '@/pages/instance/query-options'
import { injectOnboardingChecklist } from '@/providers/onboarding-checklist'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

defineOptions({
	name: 'LibraryPage',
})

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const { hasCreatedInstance, isReady } = injectOnboardingChecklist()
const showCreationModal = inject<() => void>('showCreationModal')
const pageOptions = ref<InstanceType<typeof ContextMenu>>()
const appSettings = useAppSettings()
onBeforeRouteLeave(() => {
	libraryScrollTop.value = document.querySelector('.app-viewport')?.scrollTop ?? 0
})

const messages = defineMessages({
	home: {
		id: 'app.navigation.home',
		defaultMessage: 'Home',
	},
	newInstance: {
		id: 'app.library.context-menu.create-instance',
		defaultMessage: 'New instance',
	},
	libraryActionsLabel: {
		id: 'app.library.actions.label',
		defaultMessage: 'Library actions',
	},
	hiddenFromHomeToggle: {
		id: 'app.home.modlex-hidden-from-home-toggle',
		defaultMessage: '{count} hidden from Home',
	},
	showOnHome: {
		id: 'app.home.modlex-show-on-home',
		defaultMessage: 'Show',
	},
})

useRootBreadcrumb({
	slot: 'root',
	id: 'home',
	label: formatMessage(messages.home),
	to: '/',
	visual: { type: 'icon', component: PlayIcon },
})

const instancesQuery = useQuery(instanceListQueryOptions())
const instances = computed(() => instancesQuery.data.value ?? [])

// ===== MODLEX: инстансы, скрытые с главной =====
const homeVisibleInstances = computed(() =>
	instances.value.filter((instance) => !homeHiddenInstanceIds.value.has(instance.id)),
)
const homeHiddenInstancesList = computed(() =>
	instances.value.filter((instance) => homeHiddenInstanceIds.value.has(instance.id)),
)
const showHiddenInstancesPanel = ref(false)
// ===== /MODLEX =====
if (hasCreatedInstance.value) {
	await traceStartupStep('Load library instances', () => instancesQuery.suspense()).catch(
		handleError,
	)
}

const recentInstances = computed(() =>
	homeVisibleInstances.value
		.slice()
		.sort((a, b) => dayjs(b.last_played ?? b.created).diff(dayjs(a.last_played ?? a.created))),
)

function openPageContextMenu(event: MouseEvent) {
	if (
		!(event.target instanceof HTMLElement) ||
		!event.target.hasAttribute('data-library-page-background')
	) {
		return
	}

	event.preventDefault()
	event.stopPropagation()
	pageOptions.value?.open(event, [
		{
			id: 'new_instance',
			label: formatMessage(messages.newInstance),
			icon: PlusIcon,
			action: () => showCreationModal?.(),
		},
	])
}
</script>

<template>
	<WelcomeScreen v-if="isReady && !hasCreatedInstance" />
	<div
		v-else-if="isReady"
		data-library-page-background
		class="flex flex-col gap-3 p-6"
		@contextmenu="openPageContextMenu"
	>
		<RecentWorldsList
			v-if="modlexHomeShowJumpInEff && recentInstances?.length > 0 && appSettings.showJumpIn"
			:recent-instances="recentInstances"
		/>
		<LibrarySection v-if="modlexHomeShowLibraryEff" :instances="homeVisibleInstances" />

		<!-- ===== MODLEX: список скрытых с главной инстансов ===== -->
		<div
			v-if="homeHiddenInstancesList.length > 0"
			class="mt-auto flex flex-col gap-2 pt-4 opacity-40 transition-opacity duration-150 hover:opacity-100"
			:class="{ '!opacity-100': showHiddenInstancesPanel }"
		>
			<button
				type="button"
				class="flex w-fit cursor-pointer items-center gap-1.5 border-0 bg-transparent p-0 text-sm text-secondary hover:text-primary"
				@click="showHiddenInstancesPanel = !showHiddenInstancesPanel"
			>
				<EyeOffIcon aria-hidden="true" class="size-4" />
				{{
					formatMessage(messages.hiddenFromHomeToggle, { count: homeHiddenInstancesList.length })
				}}
			</button>
			<div
				v-if="showHiddenInstancesPanel"
				class="flex flex-col gap-1 rounded-2xl border border-solid border-surface-4 bg-bg-raised p-2"
			>
				<div
					v-for="instance in homeHiddenInstancesList"
					:key="instance.id"
					class="flex items-center gap-2 rounded-xl px-2 py-1.5"
				>
					<span class="flex-1 truncate text-sm text-primary">{{ instance.name }}</span>
					<Button size="sm" @click="showInstanceOnHome(instance.id)">
						<EyeIcon aria-hidden="true" />
						{{ formatMessage(messages.showOnHome) }}
					</Button>
				</div>
			</div>
		</div>
		<!-- ===== /MODLEX ===== -->
		<ContextMenu ref="pageOptions" :label="formatMessage(messages.libraryActionsLabel)" />
	</div>
</template>
