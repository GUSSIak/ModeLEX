<script setup>
// ModLEX: source switch (GitHub releases / Modrinth / off) with a localStorage
// fallback, so plain refs instead of the upstream vue-query feed.
import { NewspaperIcon } from '@modrinth/assets'
import { ButtonLink, defineMessages, NewsArticleCard, useVIntl } from '@modrinth/ui'
import { onMounted, onScopeDispose, ref } from 'vue'

import { fetchModlexNews } from '@/helpers/modlex-github-news'
import { modlexNewsSource } from '@/helpers/modlex-settings'

const { formatMessage } = useVIntl()
const messages = defineMessages({
	viewAllNews: {
		id: 'app.news.view-all',
		defaultMessage: 'View all news',
	},
})

// ===== MODLEX NEWS SYSTEM =====
const news = ref([])
const newsLoading = ref(false)

async function loadNews() {
	const source = modlexNewsSource.value

	// Если выключено — сразу очищаем и выходим
	if (source === 'off') {
		news.value = []
		newsLoading.value = false
		return
	}

	news.value = []
	newsLoading.value = true

	try {
		if (source === 'github') {
			const items = await fetchModlexNews()
			news.value = items.map((item) => ({
				path: item.url || '#',
				thumbnail: item.image || '',
				title: item.title || 'Без названия',
				summary: item.summary || '',
				date: item.date || '',
			}))
		} else {
			const response = await fetch('https://modrinth.com/news/feed/articles.json')
			const res = await response.json()
			if (res && res.articles) {
				news.value = res.articles
					.map((article) => ({
						...article,
						path: article.link,
					}))
					.slice(0, 4)
			}
		}
	} catch (error) {
		console.error('Failed to fetch news:', error)
		try {
			const cached = localStorage.getItem('modlex_news_fallback')
			if (cached) {
				// Кэш мог лечь до сортировки; <script setup> тут без lang="ts"
				const parsed = JSON.parse(cached)
				if (Array.isArray(parsed)) {
					const timeOf = (item) => new Date(item?.date ?? 0).getTime() || 0
					news.value = [...parsed].sort((a, b) => timeOf(b) - timeOf(a))
				} else {
					news.value = parsed
				}
			}
		} catch {
			// ignore corrupted cache
		}
	} finally {
		await new Promise((resolve) => setTimeout(resolve, 300))
		newsLoading.value = false
	}
}
// ===== END MODLEX NEWS SYSTEM =====

function handleSettingsChanged() {
	loadNews()
}

onMounted(() => {
	loadNews()
	window.addEventListener('modlex-settings-changed', handleSettingsChanged)
})

onScopeDispose(() => {
	window.removeEventListener('modlex-settings-changed', handleSettingsChanged)
})
</script>

<template>
	<!-- ===== MODLEX NEWS ===== -->
	<div v-if="modlexNewsSource !== 'off'" class="p-4 flex flex-col items-center">
		<!-- Заголовок -->
		<h3 class="text-base mb-4 text-primary font-medium m-0 text-left w-full">News</h3>

		<!-- Состояние загрузки -->
		<div v-if="newsLoading" class="w-full flex flex-col items-center justify-center py-8">
			<div
				class="w-8 h-8 border-4 border-brand/30 border-t-brand rounded-full animate-spin"
			></div>
			<p class="text-secondary text-sm mt-3">Загрузка новостей...</p>
		</div>

		<!-- Новости -->
		<div
			v-else-if="news && news.length > 0"
			class="space-y-4 flex flex-col items-center w-full"
		>
			<NewsArticleCard
				v-for="(item, index) in news"
				:key="`news-${index}`"
				:article="item"
			/>
			<ButtonLink
				type="colored"
				color="brand"
				size="xl"
				:href="
					modlexNewsSource === 'github'
						? 'https://github.com/gussiak/ModeLEX/releases'
						: 'https://modrinth.com/news'
				"
				target="_blank"
				class="my-4"
			>
				<NewspaperIcon />
				{{
					modlexNewsSource === 'github'
						? 'View all releases'
						: formatMessage(messages.viewAllNews)
				}}
			</ButtonLink>
		</div>

		<!-- Нет новостей (только если не off) -->
		<div v-else class="text-secondary text-sm py-4 text-center w-full">
			Нет доступных новостей
		</div>
	</div>
	<!-- ===== END MODLEX NEWS ===== -->
</template>
