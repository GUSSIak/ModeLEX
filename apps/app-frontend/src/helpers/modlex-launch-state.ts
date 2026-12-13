import { computed, type MaybeRefOrGetter, reactive, ref, toValue } from 'vue'

const launches = reactive(new Map<string, Promise<unknown>>())

export function useModlexLaunchState(instanceId: MaybeRefOrGetter<string | undefined>) {
	const localLoading = ref(false)
	return computed({
		get: () => localLoading.value || launches.has(toValue(instanceId) ?? ''),
		set: (value: boolean) => {
			localLoading.value = value
		},
	})
}

export function launchOnce(key: string, launch: () => Promise<unknown>): Promise<unknown> {
	const existing = launches.get(key)
	if (existing) return existing
	const promise = Promise.resolve()
		.then(launch)
		.finally(() => launches.delete(key))
	launches.set(key, promise)
	return promise
}
