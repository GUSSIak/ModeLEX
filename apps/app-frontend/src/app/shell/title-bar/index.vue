<script setup lang="ts">
import { ChevronLeftIcon, ChevronRightIcon, RightArrowIcon } from '@modrinth/assets'
import { defineMessages, IconButton, useVIntl } from '@modrinth/ui'
import { computed } from 'vue'
import { useRouter } from 'vue-router'

import ModLEXAppLogo from '@/assets/modlex_app.svg?component'
import ModLEXWordmark from '@/assets/modlex_wordmark.svg?component'
import NewYearSantaHat from '@/components/ui/new-year/NewYearSantaHat.vue'
import {
	modlexNavGlassBlur,
	modlexNavGlassEnabled,
	modlexNavGlassOpacity,
	modlexShowWolfLogo,
} from '@/helpers/modlex-settings'
import { newYearDecorEnabled } from '@/helpers/new-year'

import AppActionBar from './action-bar.vue'
import Breadcrumbs from './breadcrumbs.vue'
import WindowControls from './window-controls.vue'

defineProps<{
	canNavigateBack: boolean
	canNavigateForward: boolean
	showSidebarToggle: boolean
	sidebarToggled: boolean
	betaBadge: boolean
}>()

const emit = defineEmits<{
	'toggle-sidebar': []
}>()

const router = useRouter()
const { formatMessage } = useVIntl()
const modlexNavGlassStyle = computed(() =>
	modlexNavGlassEnabled.value
		? {
				background: `color-mix(in srgb, var(--color-raised-bg) ${Math.round(modlexNavGlassOpacity.value * 100)}%, transparent)`,
				backdropFilter: `blur(${modlexNavGlassBlur.value}px) saturate(150%)`,
			}
		: undefined,
)
const messages = defineMessages({
	goBack: { id: 'app.navigation.go-back', defaultMessage: 'Go back' },
	goForward: { id: 'app.navigation.go-forward', defaultMessage: 'Go forward' },
	nextImage: { id: 'app.navigation.next-image', defaultMessage: 'Next image' },
})
</script>

<template>
	<div
		data-tauri-drag-region
		class="app-title-bar relative z-[2] flex bg-bg-raised pl-1 [grid-area:status] [.mac-traffic-lights_&]:pl-20"
		:style="modlexNavGlassStyle"
	>
		<div data-tauri-drag-region class="flex min-w-0 flex-1 items-center overflow-hidden p-2">
			<div class="relative flex shrink-0 items-center">
				<ModLEXAppLogo
					v-if="modlexShowWolfLogo"
					class="h-7 w-auto shrink-0 text-contrast pointer-events-none"
				/>
				<ModLEXWordmark
					v-else
					class="-ml-0.5 h-6 w-auto shrink-0 text-contrast pointer-events-none"
				/>
				<template v-if="newYearDecorEnabled">
					<NewYearSantaHat v-if="modlexShowWolfLogo" class="new-year-title-hat" />
					<span class="new-year-title-flake new-year-title-flake--one" aria-hidden="true">❄</span>
					<span class="new-year-title-flake new-year-title-flake--two" aria-hidden="true">❄</span>
					<span class="new-year-title-flake new-year-title-flake--three" aria-hidden="true">❄</span>
				</template>
			</div>
			<span
				v-if="betaBadge"
				data-tauri-drag-region
				class="ml-1.5 shrink-0 rounded-full bg-orange-highlight px-1.5 py-0.5 text-[10px] font-bold leading-none tracking-wide text-orange pointer-events-none select-none"
				>BETA</span
			>
			<div data-tauri-drag-region class="ml-2 flex shrink-0 items-center gap-2">
				<IconButton
					type="outlined"
					:label="formatMessage(messages.goBack)"
					class="!h-7 !min-w-7 !w-7 !border !border-surface-4 !p-0 !opacity-100"
					:disabled="!canNavigateBack"
					@click="router.back()"
				>
					<ChevronLeftIcon
						class="!size-4 !text-primary"
						:class="{ 'opacity-20': !canNavigateBack }"
					/>
				</IconButton>
				<IconButton
					type="outlined"
					:label="formatMessage(messages.goForward)"
					class="!h-7 !min-w-7 !w-7 !border !border-surface-4 !p-0 !opacity-100"
					:disabled="!canNavigateForward"
					@click="router.forward()"
				>
					<ChevronRightIcon
						class="!size-4 !text-primary"
						:class="{ 'opacity-20': !canNavigateForward }"
					/>
				</IconButton>
			</div>
			<Breadcrumbs />
		</div>
		<section data-tauri-drag-region class="flex shrink-0 ml-auto items-center">
			<IconButton
				v-if="showSidebarToggle"
				:type="sidebarToggled ? 'base' : 'quiet'"
				:label="formatMessage(messages.nextImage)"
				class="mr-3 transition-transform"
				:class="{ 'rotate-180': !sidebarToggled }"
				@click="emit('toggle-sidebar')"
			>
				<RightArrowIcon />
			</IconButton>
			<div class="flex mr-3">
				<Suspense>
					<AppActionBar />
				</Suspense>
			</div>
			<WindowControls />
		</section>
	</div>
</template>

<style scoped>
.app-title-bar {
	height: var(--top-bar-height);
	padding-right: var(--window-controls-width, 0px);
}

.new-year-title-hat {
	position: absolute;
	left: 18%;
	top: -1px;
	width: 1.35rem;
	transform: rotate(-10deg);
}

.new-year-title-flake {
	position: absolute;
	line-height: 1;
	color: rgba(191, 230, 255, 0.95);
	filter: drop-shadow(0 0 4px rgba(147, 197, 253, 0.8));
	pointer-events: none;
	user-select: none;
	animation: new-year-title-flake-drift 6s ease-in-out infinite alternate;
}

.new-year-title-flake--one {
	left: -0.15rem;
	top: 0.05rem;
	font-size: 0.78rem;
}

.new-year-title-flake--two {
	right: -0.55rem;
	top: 0.55rem;
	font-size: 0.9rem;
	animation-delay: -2s;
}

.new-year-title-flake--three {
	left: 38%;
	top: -0.15rem;
	font-size: 0.65rem;
	animation-delay: -4s;
}

@keyframes new-year-title-flake-drift {
	from {
		transform: translateY(0) rotate(0deg);
		opacity: 0.55;
	}
	to {
		transform: translateY(2px) rotate(28deg);
		opacity: 1;
	}
}

@media (prefers-reduced-motion: reduce) {
	.new-year-title-flake {
		animation: none;
	}
}
</style>
