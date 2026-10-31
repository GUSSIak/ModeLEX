<template>
	<Transition name="splash-fade" @after-leave="onAfterLeave">
		<div v-if="!doneLoading" class="splash-screen" :class="`${theme.active}-mode`">
			<div class="app-logo-wrapper" data-tauri-drag-region>
				<!-- ЛОГОТИП + НАДПИСЬ ModLEX app -->
				<svg
					id="svg1"
					version="1.1"
					width="400"
					height="80"
					viewBox="0 0 1718.6517 247.41988"
					xmlns="http://www.w3.org/2000/svg"
					xmlns:svg="http://www.w3.org/2000/svg"
					color="var(--color-contrast)"
				>
					<defs id="defs1" />
					<g id="g1" transform="translate(-5.3333333,-3.2467905)">
						<path
							id="path1"
							style="fill: currentColor; stroke: none"
							d="m 5.3333333,110.66667 c 0.3086561,13.12874 8.7021587,25.32941 17.4537047,34.66152 3.373192,3.59696 12.802602,8.99593 13.519547,14.12551 0.802655,5.74283 -11.130468,13.83176 -13.639918,19.21297 21.102773,13.91943 47.742564,18.34185 68,32.84979 15.703653,11.24662 25.390313,30.79535 46.666663,32.36318 29.0988,2.14422 38.39246,-19.43496 60,-33.26339 20.73843,-13.27222 45.83511,-17.90781 66.66667,-31.94958 -2.78599,-5.37049 -14.68722,-13.83311 -13.82511,-19.77366 0.7267,-5.00759 9.66841,-10.45665 13.05249,-13.94033 9.12093,-9.38939 17.48907,-20.81833 18.10595,-34.28601 -6.8033,-0.86056 -13.63366,-1.62081 -20,-4.3107 -7.17566,-3.03185 -18.22723,-9.130638 -20.86214,-17.022637 -1.81712,-5.442566 2.72679,-13.329488 3.98971,-18.666666 3.22888,-13.645549 4.89493,-27.328675 4.87243,-41.333334 -0.0108,-6.692688 0.67342,-19.6503293 -4.87036,-24.5082191 -4.04805,-3.5472208 -9.89512,0.2290039 -13.7963,2.1728312 -12.38994,6.1734619 -24.26435,13.7386679 -36,21.0689289 C 175.755,39.879374 150.25735,26.517741 128,29.733541 119.56809,30.951803 109.59297,37.138407 101.33333,33.406372 87.302836,27.066833 75.038055,16.747986 61.333333,9.6779785 56.669266,7.2718709 49.764048,2.5338745 44.252055,3.337443 33.053462,4.9700317 37.158168,37.385478 37.35288,45.333333 37.687714,59.000814 47.343424,75.224894 46.148148,88 44.654185,103.96745 17.657242,109.69406 5.3333333,110.66667 M 61.333333,77.333333 C 55.333995,61.781392 48.351079,40.781372 52,24 c 11.594442,2.092367 21.875702,10.933289 30.665639,18.338481 2.935395,2.472961 8.715861,6.226481 8.105967,10.75 C 89.794983,60.33197 67.794103,74.597839 61.333333,77.333333 M 234.66667,24 c 0,18.530192 -2.64702,35.975728 -9.33334,53.333333 l -32,-22.666666 C 197.01719,41.65096 221.46132,25.359863 234.66667,24 m 68,50.666667 V 229.33333 H 344 v -76 h 1.33333 l 25.67798,56 10.84261,18.62964 24.81275,1.37036 20.81274,-1.37036 L 438.99589,208 464,154.66667 h 1.33333 v 74.66666 h 41.33334 V 74.666667 c -10.77189,0 -34.32764,-4.46753 -43.47941,1.370381 -7.86528,5.017253 -12.75481,22.439586 -16.84982,30.629622 -13.38232,26.76466 -32.72562,55.26322 -41.00411,84 C 389.8632,164.16141 377.39791,135.45424 363.67078,108 c -4.24264,-8.485291 -9.39047,-26.774129 -17.5247,-31.962952 -9.15176,-5.83789 -32.70756,-1.370381 -43.47941,-1.370381 m 461.33333,0 v 44.000003 h -1.33333 c -8.3549,-26.093672 -60.70101,-22.887953 -75.42692,-3.94651 -5.53951,7.12528 -4.57308,16.80477 -4.57308,25.27984 0,20.76274 -4.10425,46.46663 0.70988,66.66667 C 690.87573,238.13318 762.31226,240.40383 764,204 h 1.33333 l 13.85393,24.52881 26.14607,0.80452 V 74.666667 H 764 m 68,0 V 229.33333 H 934.66667 V 204 H 873.33333 V 74.666667 H 832 m 129.33333,0 V 229.33333 H 1084 V 204 h -81.3333 v -38.66667 h 68 V 140 h -68 V 100 H 1084 V 74.666667 H 961.33333 m 150.66667,0 L 1137.7449,128 1148.967,152 1137.7449,176 1112,229.33333 c 9.9769,0 33.7518,4.41203 41.9867,-1.37036 3.6963,-2.59554 4.6733,-9.27624 6.0133,-13.2963 3.9997,-11.99903 8.0866,-23.97311 12,-36 4.9257,11.11242 8.1565,23.13611 12,34.66666 1.4204,4.26115 2.4752,11.78388 6.2695,14.62964 7.9401,5.955 33.2019,1.37036 43.0638,1.37036 L 1205.6625,174.66667 1195.7078,152 l 9.9547,-22.66667 27.6708,-54.666663 c -9.8619,0 -35.1237,-4.584636 -43.0638,1.370381 -3.7941,2.845602 -4.8492,10.368561 -6.2695,14.629619 -3.8435,11.530573 -7.0744,23.554293 -12,34.666663 -3.9134,-12.02689 -8.0003,-24.00099 -12,-35.999997 -1.34,-4.020009 -2.3171,-10.700805 -6.0133,-13.296285 -8.2349,-5.782409 -32.0098,-1.370381 -41.9867,-1.370381 m 184,46.666663 h 70.6667 v 36 h -1.3334 c -5.1969,-25.75514 -56.9979,-29.90472 -74.5421,-16.28086 -14.297,11.10222 -11.7522,45.2676 -9.1729,61.6142 1.783,11.29954 13.8335,16.99713 23.715,19.94342 22.1722,6.61088 57.0585,5.9092 61.3334,-22.61009 H 1368 c 7.1725,24.89897 18.332,25.33333 41.3333,25.33333 v -82.66666 c 0,-11.81499 2.2728,-25.35491 -6.8107,-34.52675 -17.4897,-17.659736 -60.358,-15.552477 -82.5226,-9.626543 -11.7368,3.137973 -23.2733,9.543903 -24,22.819953 M 1437.3333,96 V 250.66667 H 1480 v -45.33334 h 1.3333 c 5.8252,30.10191 62.4144,24.19251 78.3672,6.54218 6.7349,-7.45144 5.6328,-17.22435 5.6328,-26.54218 0,-20.88545 3.2404,-44.77925 -0.4393,-65.33333 -6.007,-33.554565 -81.6824,-35.223684 -84.894,1.33333 L 1464.895,97.370372 1437.3333,96 m 157.3334,0 v 154.66667 h 42.6666 v -45.33334 h 1.3334 c 5.8252,30.10187 62.4142,24.19255 78.3672,6.54218 6.7348,-7.4515 5.6328,-17.22429 5.6328,-26.54218 0,-20.88544 3.2404,-44.77926 -0.4393,-65.33333 -5.9608,-33.295919 -81.6805,-35.245911 -84.8941,1.33333 L 1622.2284,97.370372 1594.6667,96 m -1032.00003,5.95268 c -38.26778,6.89959 -29.33334,45.75417 -29.33334,75.38065 0,12.10547 -2.91113,28.25344 5.0669,38.43518 16.32206,20.83057 69.15356,16.91055 92.26644,11.84569 C 665.65625,219.94672 656,177.71218 656,150.66667 c 0,-10.65 2.63269,-25.36536 -3.60392,-34.66152 -13.34424,-19.890597 -45.32268,-14.67182 -65.72941,-14.67182 -7.87045,0 -16.22718,-0.78207 -24,0.61935 m -445.33334,59.38065 c -8.87706,-4.18163 -17.643572,-5.04381 -26.666663,-8.63888 -9.701381,-3.86533 -16.751908,-11.81167 -19.092591,-22.02778 -0.831212,-3.6279 -2.033116,-10.53112 2.337443,-12.47634 5.093618,-2.26704 14.782736,2.08467 19.421814,4.19958 16.196917,7.38403 29.639737,19.86352 23.999997,38.94342 m 50.66667,0 c -3.67241,-19.79303 9.0414,-32.27776 26.66667,-39.39608 4.0924,-1.65281 13.6617,-5.9747 17.86214,-3.11421 13.84222,9.4265 -10.89173,32.21029 -19.19548,34.81071 L 168,161.33333 m 1354.6667,-40 V 200 H 1480 v -78.66667 h 42.6667 m 157.3333,0 V 200 h -42.6667 V 121.33333 H 1680 M 614.66667,126.66667 V 204 h -40 v -77.33333 h 40 m 149.33333,0 V 204 h -40 v -77.33333 h 40 M 1366.6667,160 v 40 H 1324 v -40 h 42.6667 M 137.33333,185.73458 c 6.94802,-1.02667 20.95466,-1.48993 25.29013,5.4578 5.29964,8.49284 -11.23052,21.95565 -18.62346,22.63066 -16.40786,1.49815 -30.16659,-24.61605 -6.66667,-28.08846 z"
						/>
					</g>
				</svg>

				<ProgressBar class="loading-bar" :progress="Math.min(loadingProgress, 100)" />
				<span v-if="message">{{ message }}</span>
			</div>
			<div class="gradient-bg" data-tauri-drag-region></div>
			<div class="cube-bg"></div>
			<div class="base-bg"></div>
		</div>
	</Transition>
</template>

<script setup>
import { injectLoadingState } from '@modrinth/ui'
import { onMounted, ref, watch } from 'vue'

import ProgressBar from '@/components/ui/ProgressBar.vue'
import { useAppEvent } from '@/composables/use-app-event'
import { useTheme } from '@/composables/use-theme.ts'
import { debugStartup } from '@/helpers/startup-debug'

const theme = useTheme()

const doneLoading = ref(false)
const loadingProgress = ref(0)
const message = ref()

const MIN_DISPLAY_MS = 500
const mountedAt = Date.now()

const loading = injectLoadingState()
onMounted(() => debugStartup('Splash mounted'))

function onAfterLeave() {
	debugStartup('Splash fade completed', { displayedMs: Date.now() - mountedAt })
	loading.setEnabled(true)
}

watch(
	[loading.barEnabled, loading.pending],
	([barEnabled, pending]) => {
		debugStartup('Splash loading state changed', { barEnabled, pending })
		if (barEnabled) {
			return
		}

		if (pending) {
			loadingProgress.value = 0
			fakeLoadingIncrease()
			return
		}

		const elapsed = Date.now() - mountedAt
		const delay = Math.max(0, MIN_DISPLAY_MS - elapsed)
		debugStartup('Splash dismissal scheduled', { delayMs: delay, displayedMs: elapsed })

		setTimeout(() => {
			if (loading.pending.value) {
				debugStartup('Splash dismissal deferred: new loading work')
				return
			}
			doneLoading.value = true
			debugStartup('Splash fade started', { displayedMs: Date.now() - mountedAt })
		}, delay)
	},
	{ immediate: true },
)

function fakeLoadingIncrease() {
	if (loadingProgress.value < 95) {
		setTimeout(() => {
			loadingProgress.value += 2
			fakeLoadingIncrease()
		}, 5)
	}
}

useAppEvent('loading', (e) => {
	if (e.event.type === 'directory_move') {
		loadingProgress.value = 100 * (e.fraction ?? 1)
		message.value = 'Updating app directory...'
	}
})
</script>

<style scoped lang="scss">
.splash-screen {
	position: fixed;
	inset: 0;
	z-index: 10000;

	--splash-cube-image: url('@/assets/loading/cube.png');

	&.light-mode {
		--splash-cube-image: url('@/assets/loading/cube-light.webp');
	}
}

.splash-fade-leave-active {
	transition: opacity 0.3s ease-in-out;
}

.splash-fade-leave-to {
	opacity: 0;
}

.app-logo-wrapper {
	position: absolute;
	height: 100vh;
	width: 100%;

	display: flex;
	flex-direction: column;
	justify-content: center;
	align-items: center;

	gap: 1rem;
	color: var(--color-contrast);

	z-index: 9998;
}

.app-logo-wrapper svg {
	height: 4rem;
	width: auto;
	max-width: 80vw;
}

.loading-bar {
	max-width: 20rem;
}

.gradient-bg {
	position: absolute;
	height: 100vh;
	width: 100vw;
	background:
		linear-gradient(180deg, var(--splash-tint-top) 0%, var(--splash-tint-bottom) 97.29%),
		linear-gradient(0deg, var(--splash-overlay), var(--splash-overlay));
	z-index: 9997;
}

.cube-bg {
	position: absolute;

	left: 50%;
	top: 50%;
	transform: translate(-50%, -50%);

	width: 180vw;
	height: 180vh;
	background-color: var(--color-bg);

	z-index: 9996;

	&::after {
		content: '';
		position: absolute;
		inset: 0;
		background: var(--splash-cube-image) center no-repeat;
		background-size: contain;
		opacity: var(--splash-cube-opacity);
		mix-blend-mode: var(--splash-cube-blend);
	}
}

.base-bg {
	position: absolute;
	top: 0;
	left: 0;
	width: 100%;
	height: 100%;
	background: var(--color-bg);
	z-index: 9995;
}
</style>
