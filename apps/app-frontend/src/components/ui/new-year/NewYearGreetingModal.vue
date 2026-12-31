<template>
	<NewModal
		ref="modal"
		:header="formatMessage(messages.title)"
		max-width="560px"
		:on-hide="handleModalHide"
	>
		<div class="flex flex-col gap-5">
			<div class="flex flex-col items-center gap-1.5">
				<div class="new-year-logo-wrap relative w-[210px] max-w-full pt-2">
					<ModLEXAppLogo class="block h-auto w-full text-contrast" />
					<NewYearSantaHat class="new-year-logo-hat" />
				</div>
				<span class="text-xs font-medium text-secondary">
					{{ formatMessage(messages.sentAt, { time: NEW_YEAR_SENT_AT }) }}
				</span>
			</div>

			<p class="new-year-message whitespace-pre-line text-sm leading-relaxed text-primary">
				{{ messageText }}
			</p>
		</div>

		<template #actions>
			<div class="flex flex-wrap justify-end gap-2">
				<Button type="outlined" @click="hide">
					{{ formatMessage(messages.closeButton) }}
				</Button>
				<Button type="colored" color="brand" @click="openDiscord">
					<DiscordIcon class="size-4" />
					{{ formatMessage(messages.discordButton) }}
				</Button>
			</div>
		</template>
	</NewModal>
</template>

<script setup lang="ts">
import { DiscordIcon } from '@modrinth/assets'
import { Button, defineMessages, NewModal, useVIntl } from '@modrinth/ui'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, nextTick, ref, watch } from 'vue'

import ModLEXAppLogo from '@/assets/modlex_app.svg?component'
import {
	closeNewYearGreeting,
	NEW_YEAR_DISCORD_URL,
	NEW_YEAR_SENT_AT,
	newYearGreetingOpen,
	newYearGreetingVariant,
} from '@/helpers/new-year'

import NewYearSantaHat from './NewYearSantaHat.vue'

const { formatMessage } = useVIntl()

const messages = defineMessages({
	title: {
		id: 'app.new-year.title',
		defaultMessage: 'Wolfie wishes you a happy new 2027 year!',
	},
	sentAt: {
		id: 'app.new-year.sent-at',
		defaultMessage: 'Sent at {time}',
	},
	closeButton: {
		id: 'app.new-year.close-button',
		defaultMessage: 'Thanks, Wolfie!',
	},
	discordButton: {
		id: 'app.new-year.discord-button',
		defaultMessage: 'Join our Discord',
	},
	normalMessage: {
		id: 'app.new-year.normal-message',
		defaultMessage:
			'Here I was, sitting quietly in the background and counting the minutes to congratulate you first! Well, or at least one of the first... hehe\nI hope you are in good and warm company right now, with all sorts of tasty treats on the table and fireworks already booming outside! Or maybe you are watching them standing outside with friends? Either way! I wish you wonderful people by your side this year, a great mood, warmth even in the harshest winter, and hundreds of new memories!\nGood luck and success in the new year!\nAnd if you are celebrating alone... then now there are at least two of us! Thank you for staying with me!\nYou can also join our Discord channel and hang out in voice with my owner! Or maybe even more than that!',
	},
	gameMessage: {
		id: 'app.new-year.game-message',
		defaultMessage:
			"It looks like you are greeting the New Year in-game. Or maybe you are AFK right now and have already gone to celebrate with everyone? Or maybe your computer clock is just fast and I ruined everything? Either way, Wolfie wishes you a happy upcoming 2027! I hope you are spending this New Year in warm and good company, whether at the PC, at the table, or maybe already outside watching the fireworks! I wish you to spend this year among good people, with lots of warmth even in the harshest winter, a great mood, and hundreds of new memories! We wish you good luck and success in the new year! And if you are celebrating alone... I'm sorry.. But at least there are already two of us! Wolfie is grateful that you are still with him! You can join the Discord channel and chat there with Wolfie's owner! Or maybe even more than that! Who knows how many people out there are just like you?",
	},
})

const modal = ref<InstanceType<typeof NewModal>>()
let modalShown = false

const messageText = computed(() =>
	formatMessage(
		newYearGreetingVariant.value === 'game' ? messages.gameMessage : messages.normalMessage,
	),
)

function handleModalHide() {
	modalShown = false
	closeNewYearGreeting()
}

function hide() {
	closeNewYearGreeting()
}

watch(
	newYearGreetingOpen,
	(open) => {
		if (open) {
			if (modalShown) return
			modalShown = true
			nextTick(() => {
				if (!newYearGreetingOpen.value) {
					modalShown = false
					return
				}
				modal.value?.show()
			})
		} else if (modalShown) {
			modalShown = false
			modal.value?.hide()
		}
	},
	{ immediate: true },
)

async function openDiscord() {
	try {
		await openUrl(NEW_YEAR_DISCORD_URL)
	} catch (error) {
		console.warn('[new year] не удалось открыть Discord:', error)
		window.open(NEW_YEAR_DISCORD_URL, '_blank', 'noopener,noreferrer')
	}
}
</script>

<style scoped>
.new-year-logo-wrap {
	min-height: 2.25rem;
}

.new-year-logo-hat {
	position: absolute;
	left: 29.5%;
	top: 4px;
	width: 11.5%;
	height: auto;
	transform: rotate(12deg);
}

.new-year-message {
	margin: 0;
	padding: 0.9rem 1rem;
	border: 1px solid var(--surface-5);
	border-radius: var(--radius-lg);
	background: var(--surface-3);
	overflow-wrap: anywhere;
}
</style>
