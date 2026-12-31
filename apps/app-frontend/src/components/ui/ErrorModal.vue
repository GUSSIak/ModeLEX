<script setup>
import {
	CheckIcon,
	CopyIcon,
	DropdownIcon,
	FolderOpenIcon,
	GlobeIcon,
	HammerIcon,
	LogInIcon,
	UpdatedIcon,
	WrenchIcon,
	XIcon,
} from '@modrinth/assets'
import {
	Button,
	Collapsible,
	defineMessages,
	IconButton,
	injectNotificationManager,
	TeleportOverflowMenu,
	useVIntl,
} from '@modrinth/ui'
import { computed, ref } from 'vue'

import { DiscordIcon, TelegramIcon } from '@/assets/external'
import { ChatIcon } from '@/assets/icons'
import AppUpdateButton from '@/components/ui/app-update-button/index.vue'
import ModalWrapper from '@/components/ui/modal/ModalWrapper.vue'
import { handleSevereError } from '@/composables/use-error.js'
import { trackEvent } from '@/helpers/analytics'
import { login as login_flow, set_default_user } from '@/helpers/auth.js'
import { install_existing_instance } from '@/helpers/install'
import { cancel_directory_change } from '@/helpers/settings.ts'
import { showAppDbBackupsFolder } from '@/helpers/utils.js'

const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()

const messages = defineMessages({
	generic: { id: 'app.error.generic', defaultMessage: 'An error occurred' },
	auth: { id: 'app.error.auth', defaultMessage: 'Unable to sign in to Minecraft' },
	directory: { id: 'app.error.directory', defaultMessage: 'Could not change app directory' },
	loader: { id: 'app.error.loader', defaultMessage: 'No loader selected' },
	startup: { id: 'app.error.startup', defaultMessage: 'Error initializing ModLEX App' },
	network: { id: 'app.error.network', defaultMessage: 'Network issues' },
	networkBody: {
		id: 'app.error.network-body',
		defaultMessage:
			'ModLEX could not connect to Microsoft servers. Check your connection and try again. If the problem persists, follow the support article below.',
	},
	hostsBody: {
		id: 'app.error.hosts-body',
		defaultMessage:
			'Microsoft, Xbox or Minecraft rejected the connection. These services may be blocked in your hosts file. Follow the support article below.',
	},
	article: { id: 'app.error.article', defaultMessage: 'Support article' },
	another: { id: 'app.error.another', defaultMessage: 'Try another Microsoft account' },
	anotherBody: {
		id: 'app.error.another-body',
		defaultMessage: 'Check that you signed in with the account that owns Minecraft.',
	},
	anotherButton: { id: 'app.error.another-button', defaultMessage: 'Try another account' },
	firstLogin: {
		id: 'app.error.first-login',
		defaultMessage: 'Using PC Game Pass, coming from Bedrock, or just bought the game?',
	},
	firstLoginBody: {
		id: 'app.error.first-login-body',
		defaultMessage:
			'Sign in to the official Minecraft Launcher first, then return here and sign in again.',
	},
	launcher: { id: 'app.error.launcher', defaultMessage: 'Official Minecraft Launcher' },
	retryLogin: { id: 'app.error.retry-login', defaultMessage: 'Try signing in again' },
	permissions: { id: 'app.error.permissions', defaultMessage: 'Change directory permissions' },
	permissionsBody: {
		id: 'app.error.permissions-body',
		defaultMessage:
			'ModLEX cannot write to the selected directory. Adjust its permissions and try again, or cancel the directory change.',
	},
	space: { id: 'app.error.space', defaultMessage: 'Not enough space' },
	spaceBody: {
		id: 'app.error.space-body',
		defaultMessage:
			'There is not enough space on the selected disk. Free up space and try again, or cancel the directory change.',
	},
	moveBody: {
		id: 'app.error.move-body',
		defaultMessage:
			'ModLEX cannot move to the selected directory. Contact support or cancel the directory change.',
	},
	retryMove: { id: 'app.error.retry-move', defaultMessage: 'Retry directory change' },
	cancelMove: { id: 'app.error.cancel-move', defaultMessage: 'Cancel directory change' },
	startupBody: {
		id: 'app.error.startup-body',
		defaultMessage: 'ModLEX failed to load. Some files may be missing or corrupted.',
	},
	startupHelp: { id: 'app.error.startup-help', defaultMessage: 'Try the following steps:' },
	restartHelp: {
		id: 'app.error.restart-help',
		defaultMessage: 'Check your internet connection and restart the app.',
	},
	reinstallHelp: {
		id: 'app.error.reinstall-help',
		defaultMessage: 'Download and install the app again.',
	},
	updateHelp: {
		id: 'app.error.update-help',
		defaultMessage: 'If an update is available below, installing it may resolve the issue.',
	},
	loaderBody: {
		id: 'app.error.loader-body',
		defaultMessage: 'ModLEX could not find the loader version for this instance.',
	},
	repairBody: {
		id: 'app.error.repair-body',
		defaultMessage: 'Repair the instance using the button below.',
	},
	repair: { id: 'app.error.repair', defaultMessage: 'Repair instance' },
	supportBody: {
		id: 'app.error.support-body',
		defaultMessage:
			'If the issue persists, contact support and include the debug information below.',
	},
	support: { id: 'app.error.support', defaultMessage: 'Get support' },
	website: { id: 'app.error.website', defaultMessage: 'Website' },
	close: { id: 'app.error.close', defaultMessage: 'Close' },
	debug: { id: 'app.error.debug', defaultMessage: 'Debug information' },
	copyDebug: { id: 'app.error.copy-debug', defaultMessage: 'Copy debug info' },
	noMessage: { id: 'app.error.no-message', defaultMessage: 'No error message.' },
	openBackupsFolder: {
		id: 'app.error.state-init.open-backups-folder',
		defaultMessage: 'Open backups folder',
	},
})

const errorModal = ref()
const error = ref()
const closable = ref(true)
const errorCollapsed = ref(false)

const supportOptions = computed(() => [
	{
		id: 'discord',
		type: 'link',
		label: 'Discord',
		href: 'https://discord.com/invite/CGAPjG9xJa',
		target: '_blank',
	},
	{
		id: 'telegram',
		type: 'link',
		label: 'Telegram',
		href: 'https://t.me/modlexapp',
		target: '_blank',
	},
	{
		id: 'website',
		type: 'link',
		label: formatMessage(messages.website),
		href: 'https://gussiak.github.io/',
		target: '_blank',
	},
])

const title = ref(messages.generic)
const errorType = ref('unknown')
const supportLink = ref('https://support.modrinth.com')
const metadata = ref({})

defineExpose({
	async show(errorVal, context, canClose = true, source = null) {
		console.log(errorVal, context, canClose, source)
		closable.value = canClose

		if (errorVal.code?.startsWith('minecraft_auth_')) {
			title.value = messages.auth
			errorType.value = 'minecraft_auth'
			supportLink.value =
				'https://support.modrinth.com/en/articles/9038231-minecraft-sign-in-issues'

			if (errorVal.code === 'minecraft_auth_network') {
				metadata.value.network = true
			}
			if (errorVal.code === 'minecraft_auth_connection_refused') {
				metadata.value.hostsFile = true
			}
		} else if (errorVal.code?.startsWith('directory_move_')) {
			title.value = messages.directory
			errorType.value = 'directory_move'
			supportLink.value = 'https://support.modrinth.com'

			if (errorVal.code === 'directory_move_permission_denied') {
				metadata.value.readOnly = true
			}

			if (errorVal.code === 'directory_move_no_space') {
				metadata.value.notEnoughSpace = true
			}
		} else if (errorVal.code === 'no_loader_version') {
			title.value = messages.loader
			errorType.value = 'no_loader_version'
			supportLink.value = 'https://support.modrinth.com'
			metadata.value.instanceId = context.instanceId
		} else if (source === 'state_init') {
			title.value = messages.startup
			errorType.value = 'state_init'
			supportLink.value = 'https://support.modrinth.com'
		} else {
			title.value = messages.generic
			errorType.value = 'unknown'
			supportLink.value = 'https://support.modrinth.com'
			metadata.value = {}
		}

		error.value = errorVal
		errorModal.value.show()
	},
})

const loadingMinecraft = ref(false)
async function loginMinecraft() {
	try {
		loadingMinecraft.value = true
		const loggedIn = await login_flow()

		if (loggedIn) {
			await set_default_user(loggedIn.profile.id).catch(handleError)
		}

		await trackEvent('AccountLogIn', { source: 'ErrorModal' })
		loadingMinecraft.value = false
		errorModal.value.hide()
	} catch (err) {
		loadingMinecraft.value = false
		handleSevereError(err)
	}
}

async function cancelDirectoryChange() {
	try {
		await cancel_directory_change()
		window.location.reload()
	} catch (err) {
		handleError(err)
	}
}

function retryDirectoryChange() {
	window.location.reload()
}

async function openDbBackupsFolder() {
	await showAppDbBackupsFolder().catch(handleError)
}

const loadingRepair = ref(false)
async function repairInstance() {
	loadingRepair.value = true
	try {
		await install_existing_instance(metadata.value.instanceId, false)
		errorModal.value.hide()
	} catch (err) {
		handleSevereError(err)
	}
	loadingRepair.value = false
}

const hasDebugInfo = computed(
	() =>
		errorType.value === 'directory_move' ||
		errorType.value === 'minecraft_auth' ||
		errorType.value === 'state_init' ||
		errorType.value === 'no_loader_version',
)

const debugInfo = computed(
	() => error.value?.message ?? error.value ?? formatMessage(messages.noMessage),
)

const copied = ref(false)

async function copyToClipboard(text) {
	await navigator.clipboard.writeText(text)
	copied.value = true
	setTimeout(() => {
		copied.value = false
	}, 3000)
}
</script>

<template>
	<ModalWrapper ref="errorModal" :header="formatMessage(title)" :closable="closable">
		<div class="modal-body max-w-[550px]">
			<div class="markdown-body">
				<template v-if="errorType === 'minecraft_auth'">
					<template v-if="metadata.network">
						<h3>{{ formatMessage(messages.network) }}</h3>
						<p>
							{{ formatMessage(messages.networkBody) }}
							<a
								href="https://support.modrinth.com/en/articles/9038231-minecraft-sign-in-issues#h_e71a5f805f"
							>
								{{ formatMessage(messages.article) }}
							</a>
						</p>
					</template>
					<template v-else-if="metadata.hostsFile">
						<h3>{{ formatMessage(messages.network) }}</h3>
						<p>
							{{ formatMessage(messages.hostsBody) }}
							<a
								href="https://support.modrinth.com/en/articles/9038231-minecraft-sign-in-issues#h_d694a29256"
							>
								{{ formatMessage(messages.article) }}
							</a>
						</p>
					</template>
					<template v-else>
						<h3>{{ formatMessage(messages.another) }}</h3>
						<p>
							{{ formatMessage(messages.anotherBody) }}
						</p>
						<div class="cta-button">
							<button class="btn btn-primary" :disabled="loadingMinecraft" @click="loginMinecraft">
								<LogInIcon /> {{ formatMessage(messages.anotherButton) }}
							</button>
						</div>
						<h3>{{ formatMessage(messages.firstLogin) }}</h3>
						<p>
							{{ formatMessage(messages.firstLoginBody) }}
							<a href="https://www.minecraft.net/en-us/download">{{
								formatMessage(messages.launcher)
							}}</a>
						</p>
					</template>
					<div class="cta-button">
						<button class="btn btn-primary" :disabled="loadingMinecraft" @click="loginMinecraft">
							<LogInIcon /> {{ formatMessage(messages.retryLogin) }}
						</button>
					</div>
				</template>
				<template v-if="errorType === 'directory_move'">
					<template v-if="metadata.readOnly">
						<h3>{{ formatMessage(messages.permissions) }}</h3>
						<p>
							{{ formatMessage(messages.permissionsBody) }}
						</p>
					</template>
					<template v-else-if="metadata.notEnoughSpace">
						<h3>{{ formatMessage(messages.space) }}</h3>
						<p>
							{{ formatMessage(messages.spaceBody) }}
						</p>
					</template>
					<template v-else>
						<p>
							{{ formatMessage(messages.moveBody) }}
						</p>
					</template>

					<div class="cta-button">
						<button class="btn" @click="retryDirectoryChange">
							<UpdatedIcon /> {{ formatMessage(messages.retryMove) }}
						</button>
						<button class="btn btn-danger" @click="cancelDirectoryChange">
							<XIcon /> {{ formatMessage(messages.cancelMove) }}
						</button>
					</div>
				</template>
				<template v-else-if="errorType === 'state_init'">
					<p>
						{{ formatMessage(messages.startupBody) }}
					</p>
					<p>{{ formatMessage(messages.startupHelp) }}</p>
					<ul>
						<li>{{ formatMessage(messages.restartHelp) }}</li>
						<li>{{ formatMessage(messages.reinstallHelp) }}</li>
					</ul>
					<p>
						{{ formatMessage(messages.updateHelp) }}
					</p>
					<div class="cta-button">
						<AppUpdateButton />
					</div>
				</template>
				<template v-else-if="errorType === 'no_loader_version'">
					<p>{{ formatMessage(messages.loaderBody) }}</p>
					<p>{{ formatMessage(messages.repairBody) }}</p>
					<div class="cta-button">
						<button class="btn btn-primary" :disabled="loadingRepair" @click="repairInstance">
							<HammerIcon /> {{ formatMessage(messages.repair) }}
						</button>
					</div>
				</template>
				<template v-else>
					{{ debugInfo }}
				</template>
				<template v-if="hasDebugInfo">
					<div class="w-full h-[1px] bg-surface-5 mb-3"></div>
					<p>
						{{ formatMessage(messages.supportBody) }}
						<a :href="supportLink">{{ formatMessage(messages.support) }}</a>
					</p>
				</template>
			</div>
			<div class="flex items-center gap-2">
				<TeleportOverflowMenu
					:label="formatMessage(messages.support)"
					:icon-only="false"
					:options="supportOptions"
				>
					<ChatIcon /> {{ formatMessage(messages.support) }}
					<DropdownIcon aria-hidden="true" class="h-4 w-4" />
					<template #discord> <DiscordIcon aria-hidden="true" /> Discord </template>
					<template #telegram> <TelegramIcon aria-hidden="true" /> Telegram </template>
					<template #website>
						<GlobeIcon aria-hidden="true" /> {{ formatMessage(messages.website) }}
					</template>
				</TeleportOverflowMenu>
				<Button v-if="closable" native-type="button" @click="errorModal.hide()"
					><XIcon /> {{ formatMessage(messages.close) }}</Button
				>
			</div>
			<template v-if="hasDebugInfo">
				<div class="flex flex-col gap-2">
					<div class="w-full h-[1px] bg-surface-5"></div>

					<div class="overflow-clip">
						<button
							class="flex items-center justify-between w-full bg-transparent border-0 py-4 cursor-pointer"
							@click="errorCollapsed = !errorCollapsed"
						>
							<span class="flex items-center gap-2 text-contrast font-extrabold m-0">
								<WrenchIcon class="h-4 w-4" />
								{{ formatMessage(messages.debug) }}
							</span>
							<DropdownIcon
								class="h-5 w-5 text-secondary transition-transform"
								:class="{ 'rotate-180': !errorCollapsed }"
							/>
						</button>
						<Collapsible :collapsed="errorCollapsed">
							<div
								class="p-3 bg-surface-2 rounded-2xl text-xs grid grid-cols-[1fr_auto] max-w-full items-start"
							>
								<div
									class="m-0 p-0 rounded-none bg-transparent text-sm font-mono break-words overflow-auto"
								>
									{{ debugInfo }}
									<button class="btn" @click="openDbBackupsFolder">
										<FolderOpenIcon aria-hidden="true" />
										{{ formatMessage(messages.openBackupsFolder) }}
									</button>
								</div>
								<IconButton
									v-tooltip="formatMessage(messages.copyDebug)"
									:label="formatMessage(messages.copyDebug)"
									:disabled="copied"
									@click="copyToClipboard(debugInfo)"
								>
									<template v-if="copied"> <CheckIcon class="text-green" /> </template>
									<template v-else> <CopyIcon /> </template>
								</IconButton>
							</div>
						</Collapsible>
					</div>
				</div>
			</template>
		</div>
	</ModalWrapper>
</template>

<style>
.light-mode {
	--color-orange-bg: rgba(255, 163, 71, 0.2);
}

.dark-mode,
.oled-mode {
	--color-orange-bg: rgba(224, 131, 37, 0.2);
}
</style>

<style scoped lang="scss">
.cta-button {
	display: flex;
	align-items: center;
	justify-content: center;
	padding: 0.5rem;
	gap: 0.5rem;
}

.warning-banner {
	display: flex;
	flex-direction: column;
	gap: 0.5rem;
	padding: var(--gap-lg);
	background-color: var(--color-orange-bg);
	border: 2px solid var(--color-orange);
	border-radius: var(--radius-md);
	margin-bottom: 1rem;
}

.warning-banner__title {
	display: flex;
	align-items: center;
	gap: 0.5rem;
	font-weight: 700;

	svg {
		color: var(--color-orange);
		height: 1.5rem;
		width: 1.5rem;
	}
}

.modal-body {
	display: flex;
	flex-direction: column;
	gap: var(--gap-md);
}

.markdown-body {
	overflow: auto;
}
</style>
