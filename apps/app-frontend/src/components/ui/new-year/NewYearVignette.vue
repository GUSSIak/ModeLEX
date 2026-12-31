<template>
	<div class="new-year-vignette pointer-events-none fixed inset-0" aria-hidden="true"></div>
</template>

<script setup lang="ts"></script>

<style scoped>
.new-year-vignette {
	z-index: 490;
	background:
		linear-gradient(to bottom, rgba(186, 230, 253, 0.06), transparent 8%),
		linear-gradient(to top, rgba(186, 230, 253, 0.07), transparent 9%),
		linear-gradient(to right, rgba(186, 230, 253, 0.05), transparent 6%),
		linear-gradient(to left, rgba(186, 230, 253, 0.05), transparent 6%),
		radial-gradient(130% 110% at 50% 50%, transparent 72%, rgba(125, 211, 252, 0.07) 100%);
}

:global(html:has(.disable-advanced-rendering)) .new-year-vignette {
	background: none;
}
</style>
