<!-- ModLEX: показывается вместо правой панели, когда она скрыта в настройках
     (Настройки → ModLEX → Внешний вид). Просто оборачивает AccountsCard в
     плавающий позиционированный контейнер — раскрывающийся вид аккаунта
     (аватар/имя/тип + шеврон) у неё уже готов, ничего своего не рисуем.
     Если modlexHideFloatingAccountWidget включён — плашка сворачивается до
     узкого «хвостика» у правого края и разворачивается при наведении (полностью
     пропадать не должна — иначе непонятно, что она вообще есть). На экране
     инстанса «хвостик» включён всегда: иначе плашка перегораживает кнопку игры. -->
<script setup lang="ts">
import { computed, onScopeDispose, ref } from 'vue'
import { useRoute } from 'vue-router'

import AccountsCard from '@/components/ui/AccountsCard.vue'
import {
	modlexFloatingGlassEffect,
	modlexHideFloatingAccountWidget,
} from '@/helpers/modlex-settings'

// На инстансе кнопка игры стоит справа в хедере и видимая плашка её
// закрывает — там «хвостик» включён всегда, независимо от настройки.
const route = useRoute()
const forceAutoHide = computed(() => route.path.startsWith('/instance'))
const autoHide = computed(() => modlexHideFloatingAccountWidget.value || forceAutoHide.value)
const expanded = ref(false)
const card = ref<InstanceType<typeof AccountsCard> | null>(null)

let hideTimer: ReturnType<typeof setTimeout> | undefined

function expandWidget() {
	if (!autoHide.value) return
	clearTimeout(hideTimer)
	expanded.value = true
}

// Сначала даём свернуться раскрытому списку аккаунтов и только потом уводим
// саму плашку в хвостик — иначе она схлопывается слишком резко.
function collapseWidget() {
	clearTimeout(hideTimer)
	if (!autoHide.value) return
	if (!card.value?.collapse()) {
		expanded.value = false
		return
	}
	hideTimer = setTimeout(() => {
		expanded.value = false
	}, 280)
}

onScopeDispose(() => clearTimeout(hideTimer))
</script>

<template>
	<div
		class="floating-account-widget"
		:class="{
			'floating-account-widget--auto-hide': autoHide,
			'floating-account-widget--expanded': autoHide && expanded,
			'floating-account-widget--glass': modlexFloatingGlassEffect,
		}"
		@mouseenter="expandWidget"
		@mouseleave="collapseWidget"
	>
		<div class="floating-account-widget__panel">
			<suspense>
				<AccountsCard ref="card" />
			</suspense>
		</div>
	</div>
</template>

<style scoped>
.floating-account-widget {
	position: fixed;
	top: calc(var(--top-bar-height, 3rem) + 0.75rem);
	right: 1rem;
	z-index: 40;
	width: 260px;
	transition:
		width 0.24s cubic-bezier(0.4, 0, 0.2, 1),
		right 0.24s cubic-bezier(0.4, 0, 0.2, 1);
}

/* Свёрнутое состояние — не полноразмерная плашка за краем экрана, а реально
   сжатая до «хвостика» карточка: видно ровно её левый край у самого края
   экрана, всё остальное обрезано. */
.floating-account-widget--auto-hide:not(.floating-account-widget--expanded) {
	right: 0;
	width: 0.875rem;
	overflow: hidden;
}

.floating-account-widget__panel {
	width: 260px;
}

/* Невидимый мостик от плашки до края экрана: при развороте правый край
   отъезжает на 1rem, и курсор, стоящий у самого края, иначе оказывался бы
   вне плашки — из-за чего она бесконечно разворачивалась и сворачивалась. */
.floating-account-widget--auto-hide::after {
	content: '';
	position: absolute;
	top: 0;
	right: -1rem;
	width: 1rem;
	height: 100%;
}

/* ModLEX: "эффект стекла" — AccountsCard красит себя сплошным bg-button-bg
   изнутри (Tailwind-класс), поэтому переопределяем его снаружи через :deep. */
.floating-account-widget--glass :deep(.bg-button-bg) {
	background: color-mix(in srgb, var(--color-button-bg) 55%, transparent);
	/* ModLEX: сборка (не dev) минифицирует "backdrop-filter: X; -webkit-backdrop-filter: X;"
	   так, что стандартное свойство пропадает из готового CSS, остаётся только
	   -webkit-. WebView2 (современный Chromium) уже давно поддерживает
	   непрефиксованное свойство и вовсе не нуждается в -webkit- — просто не
	   пишем его, чтобы минификатору не с чем было схлопывать. */
	backdrop-filter: blur(16px) saturate(160%);
}
</style>
