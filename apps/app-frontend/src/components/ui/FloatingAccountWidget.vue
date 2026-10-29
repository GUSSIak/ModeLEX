<!-- ModLEX: показывается вместо правой панели, когда она скрыта в настройках
     (Настройки → ModLEX → Внешний вид). Просто оборачивает AccountsCard в
     плавающий позиционированный контейнер — раскрывающийся вид аккаунта
     (аватар/имя/тип + шеврон) у неё уже готов, ничего своего не рисуем.
     Если modlexHideFloatingAccountWidget включён — плашка уезжает за правый
     край экрана, оставляя небольшой видимый "хвостик", и выезжает обратно
     при наведении (полностью пропадать не должна — иначе непонятно, что она
     вообще есть). На экране инстанса «хвостик» включён
     всегда: иначе плашка перегораживает кнопку игры. -->
<script setup lang="ts">
import { computed } from 'vue'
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
</script>

<template>
	<div
		class="floating-account-widget"
		:class="{
			'floating-account-widget--auto-hide':
				modlexHideFloatingAccountWidget || forceAutoHide,
			'floating-account-widget--glass': modlexFloatingGlassEffect,
		}"
	>
		<suspense>
			<AccountsCard />
		</suspense>
	</div>
</template>

<style scoped>
.floating-account-widget {
	position: fixed;
	top: calc(var(--top-bar-height, 3rem) + 0.75rem);
	right: 1rem;
	z-index: 40;
	width: 260px;
	transition: transform 0.25s ease-out;
}

/* Хвостик прижат к самому краю экрана (+1rem), чтобы не цеплять поля
   правых кнопок хедера, которые стоят не вплотную к краю. */
.floating-account-widget--auto-hide {
	transform: translateX(calc(100% + 1rem - 0.875rem));
}

.floating-account-widget--auto-hide:hover {
	transform: translateX(0);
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
