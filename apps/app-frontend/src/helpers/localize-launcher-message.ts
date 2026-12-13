import i18n from '@/i18n.config'

export function localizeLauncherMessage(message: string): string {
	let match = message.match(
		/^Java (\d+) is required for this instance but is not installed\. Downloading it automatically\.$/,
	)
	if (match) return i18n.global.t('app.java.auto-install', { version: match[1] })
	match = message.match(/^(.*?) has no Java (\d+) build\. Switching to (.*?)\.$/)
	if (match)
		return i18n.global.t('app.java.source-fallback', {
			source: match[1],
			version: match[2],
			next: match[3],
		})
	match = message.match(/^Looking for a Java (\d+) package$/)
	if (match) return i18n.global.t('app.java.find-package', { version: match[1] })
	match = message.match(/^Downloading from (.*)$/)
	if (match) return i18n.global.t('app.java.downloading-from', { source: match[1] })
	const keys: Record<string, string> = {
		'Download complete, extracting Java': 'app.java.extracting',
		'Extracting java': 'app.java.extracting',
		'Done extracting java': 'app.java.extracted',
	}
	return keys[message] ? i18n.global.t(keys[message]) : message
}
