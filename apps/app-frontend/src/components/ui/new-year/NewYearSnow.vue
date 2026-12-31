<template>
	<canvas
		ref="canvasRef"
		aria-hidden="true"
		class="new-year-snow pointer-events-none fixed inset-0 h-full w-full"
	/>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'

import { newYearSnowEnabled } from '@/helpers/new-year'

interface Flake {
	x: number
	y: number
	radius: number
	speed: number
	drift: number
	phase: number
	alpha: number
}

const canvasRef = ref<HTMLCanvasElement | null>(null)

let context: CanvasRenderingContext2D | null = null
const flakes: Flake[] = []
let width = 0
let height = 0
let pixelRatio = 1
let targetCount = 0
let animationFrame = 0
let lastFrame = 0
let running = false
let reducedMotion = false
let reducedMotionQuery: MediaQueryList | null = null

function random(min: number, max: number) {
	return Math.random() * (max - min) + min
}

function clamp(value: number, min: number, max: number) {
	return Math.min(max, Math.max(min, value))
}

function createFlake(initial: boolean): Flake {
	const radius = random(1.2, 3)
	return {
		x: random(0, Math.max(width, 1)),
		y: initial ? random(0, Math.max(height, 1)) : random(-60, -4),
		radius,
		speed: random(30, 82) * (0.6 + radius / 4),
		drift: random(10, 28),
		phase: random(0, Math.PI * 2),
		alpha: random(0.65, 0.98),
	}
}

function syncFlakeCount(seed: boolean) {
	if (flakes.length < targetCount) {
		while (flakes.length < targetCount) {
			flakes.push(createFlake(seed))
		}
	} else if (flakes.length > targetCount) {
		flakes.length = targetCount
	}
}

function resize() {
	const canvas = canvasRef.value
	if (!canvas) return

	width = window.innerWidth
	height = window.innerHeight
	pixelRatio = Math.min(window.devicePixelRatio || 1, 2)
	canvas.width = Math.round(width * pixelRatio)
	canvas.height = Math.round(height * pixelRatio)

	targetCount = clamp(Math.round((width * height) / 7_000), 100, 210)
	syncFlakeCount(flakes.length === 0)
}

function simulate(deltaSeconds: number) {
	const dt = Math.min(deltaSeconds, 0.05)
	for (const flake of flakes) {
		flake.phase += dt * 1.1
		flake.y += flake.speed * dt
		flake.x += Math.sin(flake.phase) * flake.drift * dt

		if (flake.y - flake.radius > height) {
			flake.y = -flake.radius - random(0, 40)
			flake.x = random(0, Math.max(width, 1))
		}
		if (flake.x < -12) flake.x = width + 12
		else if (flake.x > width + 12) flake.x = -12
	}
}

function render() {
	if (!context) return
	context.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0)
	context.clearRect(0, 0, width, height)

	for (const flake of flakes) {
		context.beginPath()
		context.fillStyle = `rgba(255, 255, 255, ${flake.alpha})`
		context.arc(flake.x, flake.y, flake.radius, 0, Math.PI * 2)
		context.fill()
	}
}

function tick(timestamp: number) {
	if (!running) return
	const delta = lastFrame ? (timestamp - lastFrame) / 1000 : 0.016
	lastFrame = timestamp
	simulate(delta)
	render()
	animationFrame = requestAnimationFrame(tick)
}

function start() {
	if (!newYearSnowEnabled.value) return
	const canvas = canvasRef.value
	if (!canvas) return

	if (!context) {
		context = canvas.getContext('2d')
		if (!context) return
	}

	resize()
	render()

	if (reducedMotion || running) return

	running = true
	lastFrame = 0
	animationFrame = requestAnimationFrame(tick)
}

function stop() {
	running = false
	if (animationFrame) {
		cancelAnimationFrame(animationFrame)
		animationFrame = 0
	}
	lastFrame = 0
	const canvas = canvasRef.value
	if (context && canvas && canvas.width && canvas.height) {
		context.setTransform(1, 0, 0, 1, 0, 0)
		context.clearRect(0, 0, canvas.width, canvas.height)
	}
}

function updateAnimation() {
	if (newYearSnowEnabled.value) {
		start()
	} else {
		stop()
	}
}

function handleResize() {
	updateAnimation()
}

function handleReducedMotionChange(event: MediaQueryListEvent) {
	reducedMotion = event.matches
	stop()
	updateAnimation()
}

watch(
	[canvasRef, newYearSnowEnabled],
	() => {
		stop()
		updateAnimation()
	},
	{ flush: 'post' },
)

onMounted(() => {
	reducedMotionQuery = window.matchMedia('(prefers-reduced-motion: reduce)')
	reducedMotion = reducedMotionQuery.matches
	reducedMotionQuery.addEventListener('change', handleReducedMotionChange)
	window.addEventListener('resize', handleResize)

	updateAnimation()
})

onBeforeUnmount(() => {
	stop()
	reducedMotionQuery?.removeEventListener('change', handleReducedMotionChange)
	window.removeEventListener('resize', handleResize)
	context = null
})
</script>

<style scoped>
.new-year-snow {
	z-index: 500;
}
</style>
