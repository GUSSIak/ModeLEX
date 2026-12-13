import { computed, type MaybeRefOrGetter, ref, toValue } from 'vue'

import { useAppEvent } from '@/composables/use-app-event'
import { type LoadingBar, progress_bars_list } from '@/helpers/state'

const bars = ref<LoadingBar[]>([])
const pending = ref(new Set<number>())
let refreshGeneration = 0

async function refresh() {
	const generation = ++refreshGeneration
	const result = await progress_bars_list()
	if (generation === refreshGeneration) {
		bars.value = Object.values(result).filter((bar) => bar.bar_type?.type === 'java_download')
	}
}

export function useModlexJavaInstall(version: MaybeRefOrGetter<number | null>) {
	void refresh().catch(console.error)
	useAppEvent('loading', () => void refresh().catch(console.error))
	const bar = computed(() =>
		bars.value.find((bar) => Number(bar.bar_type?.version) === toValue(version)),
	)
	const installing = computed({
		get: () => pending.value.has(Number(toValue(version))) || !!bar.value,
		set: (value: boolean) => {
			const key = Number(toValue(version))
			if (value) pending.value.add(key)
			else pending.value.delete(key)
			void refresh().catch(console.error)
		},
	})
	const progress = computed(() =>
		Math.round(
			Math.min(100, Math.max(0, ((bar.value?.current ?? 0) / (bar.value?.total || 100)) * 100)),
		),
	)
	return { installing, bar, progress }
}
