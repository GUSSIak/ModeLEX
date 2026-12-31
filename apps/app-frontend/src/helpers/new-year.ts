import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, ref, watch } from 'vue'

import {
	modlexNewYearDecor,
	modlexNewYearForce,
	modlexNewYearSkin,
	modlexNewYearSnow,
} from '@/helpers/modlex-settings'

export type NewYearVariant = 'normal' | 'game'

export const NEW_YEAR_DISCORD_URL = 'https://discord.com/invite/CGAPjG9xJa'
export const NEW_YEAR_SENT_AT = '00:00 01.01.2027'

export const NEW_YEAR_START = new Date(2027, 0, 1, 0, 0, 0, 0)
const HOLIDAY_END = new Date(2027, 0, 15, 0, 0, 0, 0)

interface StoredNewYearState {
	acknowledged: boolean
	unread: boolean
	variant: NewYearVariant | null
	triggered: boolean
}

interface NewYearEventPayload {
	in_game?: boolean
	auto_open?: boolean
}

const EMPTY_STATE: StoredNewYearState = {
	acknowledged: false,
	unread: false,
	variant: null,
	triggered: false,
}

function normalizeStoredState(raw: unknown): StoredNewYearState {
	if (!raw || typeof raw !== 'object') return { ...EMPTY_STATE }
	const value = raw as Partial<StoredNewYearState>
	return {
		acknowledged: value.acknowledged === true,
		unread: value.unread === true,
		variant: value.variant === 'game' ? 'game' : value.variant === 'normal' ? 'normal' : null,
		triggered: value.triggered === true,
	}
}

export function isNewYearHolidayPeriod(date: Date): boolean {
	const month = date.getMonth()
	const day = date.getDate()
	return (month === 11 && day >= 20) || (month === 0 && day <= 14)
}

export function isNewYearSettingsAvailable(date: Date): boolean {
	const month = date.getMonth()
	const day = date.getDate()
	return (month === 11 && day >= 5) || month === 0 || month === 1
}

const newYearNow = ref(new Date())
const greetingOpen = ref(false)
const greetingVariant = ref<NewYearVariant>('normal')
const unread = ref(false)
const acknowledged = ref(false)
const triggered = ref(false)

let initialized = false
let initialization: Promise<void> | null = null
let clockTimer: ReturnType<typeof setInterval> | null = null
let catchUpInFlight = false
let catchUpDone = false
let persistChain: Promise<void> = Promise.resolve()

export const newYearHolidayPeriod = computed(() => isNewYearHolidayPeriod(newYearNow.value))
export const newYearSettingsAvailable = computed(() => isNewYearSettingsAvailable(newYearNow.value))

export const newYearActive = computed(
	() => modlexNewYearSkin.value && (newYearHolidayPeriod.value || modlexNewYearForce.value),
)

export const newYearSnowEnabled = computed(() => newYearActive.value && modlexNewYearSnow.value)

export const newYearDecorEnabled = computed(() => newYearActive.value && modlexNewYearDecor.value)

export const isNewYearPeriod = computed(() => newYearActive.value)

export const newYearGreetingOpen = computed(() => greetingOpen.value)
export const newYearGreetingVariant = computed(() => greetingVariant.value)
export const newYearUnread = computed(() => unread.value)
export const newYearAcknowledged = computed(() => acknowledged.value)

export const newYearAfterMidnight = computed(
	() => newYearNow.value >= NEW_YEAR_START && newYearNow.value < HOLIDAY_END,
)

export const newYearButtonVisible = computed(
	() => newYearActive.value && newYearAfterMidnight.value,
)

function refreshNow() {
	newYearNow.value = new Date()
}

async function loadStoredState(): Promise<StoredNewYearState> {
	try {
		return normalizeStoredState(await invoke<StoredNewYearState>('new_year_get_state'))
	} catch (error) {
		console.warn('[new year] не удалось прочитать состояние из базы данных:', error)
		return { ...EMPTY_STATE }
	}
}

function saveStoredState(state: StoredNewYearState) {
	persistChain = persistChain
		.catch(() => undefined)
		.then(() => invoke('new_year_set_state', { state }))
		.catch((error) => {
			console.warn('[new year] не удалось сохранить состояние в базу данных:', error)
		})
}

function persist() {
	saveStoredState({
		acknowledged: acknowledged.value,
		unread: unread.value,
		variant: greetingVariant.value,
		triggered: triggered.value,
	})
}

function showGreeting(variant: NewYearVariant) {
	greetingVariant.value = variant
	greetingOpen.value = true
}

export function openNewYearGreeting(variant?: NewYearVariant) {
	refreshNow()
	if (!newYearActive.value || !newYearAfterMidnight.value) return
	const resolvedVariant: NewYearVariant = variant ?? greetingVariant.value
	greetingVariant.value = resolvedVariant
	acknowledged.value = true
	unread.value = false
	triggered.value = true
	persist()
	showGreeting(resolvedVariant)
}

export async function detectNewYearVariant(): Promise<NewYearVariant> {
	try {
		const inGame = await invoke<boolean>('new_year_is_game_running')
		return inGame ? 'game' : 'normal'
	} catch (error) {
		console.warn('[new year] не удалось проверить запущенную игру:', error)
		return 'normal'
	}
}

export async function openNewYearGreetingForCurrentState() {
	refreshNow()
	if (!newYearActive.value || !newYearAfterMidnight.value) return
	await initNewYearGreeting()
	const variant =
		acknowledged.value && greetingVariant.value
			? greetingVariant.value
			: await detectNewYearVariant()
	openNewYearGreeting(variant)
}

export function closeNewYearGreeting() {
	greetingOpen.value = false
}

function handleMidnightEvent(payload: NewYearEventPayload | null) {
	const variant: NewYearVariant = payload?.in_game ? 'game' : 'normal'
	refreshNow()
	if (newYearNow.value < NEW_YEAR_START) return
	catchUpDone = true
	greetingVariant.value = variant
	triggered.value = true

	if (payload?.auto_open) {
		acknowledged.value = true
		unread.value = false
		persist()
		showGreeting(variant)
		return
	}

	unread.value = true
	acknowledged.value = true
	persist()
}

function handleOpenGreetingEvent(payload: NewYearEventPayload | null) {
	const variant: NewYearVariant = payload?.in_game ? 'game' : 'normal'
	refreshNow()
	if (newYearNow.value < NEW_YEAR_START) return
	catchUpDone = true
	greetingVariant.value = variant
	triggered.value = true
	acknowledged.value = true
	unread.value = false
	persist()
	showGreeting(variant)
}

export function initNewYearGreeting() {
	if (initialized) return initialization ?? Promise.resolve()
	initialized = true
	refreshNow()

	if (!clockTimer) {
		clockTimer = setInterval(refreshNow, 15_000)
	}

	initialization = (async () => {
		const stored = await loadStoredState()
		acknowledged.value = stored.acknowledged
		unread.value = stored.unread
		triggered.value = stored.triggered
		if (stored.variant) {
			greetingVariant.value = stored.variant
		}

		refreshNow()
		if (stored.unread && newYearActive.value && newYearAfterMidnight.value) {
			catchUpDone = true
			acknowledged.value = true
			unread.value = false
			showGreeting(greetingVariant.value)
			persist()
		}

		try {
			await listen<NewYearEventPayload>('new-year://midnight', (event) => {
				handleMidnightEvent(event.payload)
			})
			await listen<NewYearEventPayload>('new-year://open-greeting', (event) => {
				handleOpenGreetingEvent(event.payload)
			})
		} catch (error) {
			console.warn('[new year] не удалось подписаться на события:', error)
		}
	})()

	return initialization
}

export function resetNewYearGreetingForDev() {
	if (!import.meta.env.DEV) return
	catchUpDone = true
	greetingOpen.value = false
	unread.value = false
	acknowledged.value = false
	triggered.value = false
	greetingVariant.value = 'normal'
	saveStoredState({ ...EMPTY_STATE })
	refreshNow()
}

export async function checkNewYearCatchUp() {
	if (catchUpInFlight || catchUpDone) return
	await initNewYearGreeting()
	refreshNow()
	if (!newYearActive.value || !newYearAfterMidnight.value) return
	if (acknowledged.value || triggered.value) {
		catchUpDone = true
		return
	}

	catchUpInFlight = true
	try {
		await new Promise((resolve) => setTimeout(resolve, 1500))
		if (catchUpDone || acknowledged.value || triggered.value) return

		const variant = await detectNewYearVariant()
		refreshNow()
		if (
			catchUpDone ||
			acknowledged.value ||
			triggered.value ||
			!newYearActive.value ||
			!newYearAfterMidnight.value
		) {
			return
		}
		greetingVariant.value = variant
		acknowledged.value = true
		unread.value = false
		triggered.value = true
		persist()
		showGreeting(variant)
		catchUpDone = true
	} finally {
		catchUpInFlight = false
	}
}

if (typeof document !== 'undefined') {
	watch(
		newYearActive,
		(active) => {
			document.documentElement.classList.toggle('new-year-active', active)
		},
		{ immediate: true },
	)
}

watch(newYearActive, (active) => {
	if (!active) {
		greetingOpen.value = false
	}
})
