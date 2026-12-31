<template>
	<svg
		class="new-year-santa-hat"
		viewBox="0 0 64 48"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
		aria-hidden="true"
	>
		<path
			d="M10 34C14 18 30 6 50 10C58 12 61 20 58 30C52 24 42 22 34 24C24 26 18 30 10 34Z"
			fill="#dc2626"
		/>
		<path
			d="M10 34C18 28 30 25 40 25C48 25 54 27 58 30"
			stroke="#991b1b"
			stroke-width="2"
			stroke-linecap="round"
			opacity="0.45"
		/>
		<path
			d="M8 32C20 24 42 22 58 30C62 32 62 38 56 39C40 32 24 34 12 42C6 44 4 36 8 32Z"
			fill="#fff7ed"
			stroke="#e2e8f0"
			stroke-width="1.5"
		/>
		<circle cx="56" cy="14" r="7" fill="#fff7ed" stroke="#e2e8f0" stroke-width="1.5" />
		<circle cx="52" cy="11" r="2.2" fill="#ffffff" opacity="0.85" />
	</svg>
</template>

<script setup lang="ts"></script>

<style scoped>
.new-year-santa-hat {
	display: block;
	pointer-events: none;
	filter: drop-shadow(0 2px 4px rgba(15, 23, 42, 0.35));
}
</style>
