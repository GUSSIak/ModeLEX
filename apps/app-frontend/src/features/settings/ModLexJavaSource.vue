<script setup lang="ts">
import { defineMessages, DropdownSelect, useVIntl } from '@modrinth/ui'

import { useDefaultInstanceSettings } from './instance-defaults/use-default-instance-settings'

const { settings } = useDefaultInstanceSettings(
	(value) => ({ source: value.modlex_java_download_source }),
	(value) => ({ modlex_java_download_source: value.source }),
)

const options = ['auto', 'adoptium', 'zulu', 'microsoft']
const { formatMessage } = useVIntl()
const messages = defineMessages({
	title: { id: 'app.modlex.java-source.title', defaultMessage: 'Java download source' },
	auto: {
		id: 'app.modlex.java-source.auto',
		defaultMessage: 'Automatic (choose an available source)',
	},
	description: {
		id: 'app.modlex.java-source.description',
		defaultMessage:
			'Where ModLEX downloads Java when the required version is missing. Automatic tries Temurin, Zulu and Microsoft in order. If a source is unavailable, another one is tried. All are official OpenJDK distributions.',
	},
})

function label(value: string) {
	return (
		{
			auto: formatMessage(messages.auto),
			adoptium: 'Eclipse Temurin (Adoptium)',
			zulu: 'Azul Zulu',
			microsoft: 'Microsoft OpenJDK',
		}[value] ?? value
	)
}
</script>

<template>
	<div v-if="settings" class="flex flex-col gap-2.5">
		<h2 class="m-0 text-lg font-semibold text-contrast">{{ formatMessage(messages.title) }}</h2>
		<DropdownSelect
			v-model="settings.source"
			name="java-download-source"
			:options="options"
			:display-name="label"
		/>
		<p class="m-0 leading-tight text-secondary">
			{{ formatMessage(messages.description) }}
		</p>
	</div>
</template>
