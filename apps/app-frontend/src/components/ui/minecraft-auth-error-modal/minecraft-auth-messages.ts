import { defineMessages } from '@modrinth/ui'

export const minecraftAuthMessages = defineMessages({
	minecraft_auth_token_expired: {
		id: 'app.auth-error.minecraft_auth_token_expired.body',
		defaultMessage:
			'Your saved Microsoft sign-in token has expired or was revoked, so ModLEX App cannot refresh your Minecraft session.',
	},
	minecraft_auth_token_expired_0: {
		id: 'app.auth-error.minecraft_auth_token_expired.step-0',
		defaultMessage: 'Sign out of the affected Minecraft account in ModLEX App',
	},
	minecraft_auth_token_expired_1: {
		id: 'app.auth-error.minecraft_auth_token_expired.step-1',
		defaultMessage: 'Sign in to the account again',
	},
	minecraft_auth_token_expired_2: {
		id: 'app.auth-error.minecraft_auth_token_expired.step-2',
		defaultMessage: 'Once the new sign-in finishes, try launching Minecraft again',
	},
	minecraft_auth_clock_out_of_sync: {
		id: 'app.auth-error.minecraft_auth_clock_out_of_sync.body',
		defaultMessage:
			'Xbox services rejected the first sign-in response. This is most often caused by your system clock or time zone being out of sync.',
	},
	minecraft_auth_clock_out_of_sync_0: {
		id: 'app.auth-error.minecraft_auth_clock_out_of_sync.step-0',
		defaultMessage: 'Open your system date and time settings',
	},
	minecraft_auth_clock_out_of_sync_1: {
		id: 'app.auth-error.minecraft_auth_clock_out_of_sync.step-1',
		defaultMessage: 'Turn on automatic time zone and automatic time, if available',
	},
	minecraft_auth_clock_out_of_sync_2: {
		id: 'app.auth-error.minecraft_auth_clock_out_of_sync.step-2',
		defaultMessage: 'Use the sync option in your system settings to synchronize the clock',
	},
	minecraft_auth_clock_out_of_sync_3: {
		id: 'app.auth-error.minecraft_auth_clock_out_of_sync.step-3',
		defaultMessage: 'Restart ModLEX App',
	},
	minecraft_auth_clock_out_of_sync_4: {
		id: 'app.auth-error.minecraft_auth_clock_out_of_sync.step-4',
		defaultMessage: 'Try signing in again',
	},
	minecraft_auth_rate_limited: {
		id: 'app.auth-error.minecraft_auth_rate_limited.body',
		defaultMessage:
			'Microsoft or Minecraft temporarily blocked the sign-in request because there were too many recent attempts.',
	},
	minecraft_auth_rate_limited_0: {
		id: 'app.auth-error.minecraft_auth_rate_limited.step-0',
		defaultMessage: 'Wait about an hour before trying again',
	},
	minecraft_auth_rate_limited_1: {
		id: 'app.auth-error.minecraft_auth_rate_limited.step-1',
		defaultMessage: 'Restart ModLEX App after waiting',
	},
	minecraft_auth_rate_limited_2: {
		id: 'app.auth-error.minecraft_auth_rate_limited.step-2',
		defaultMessage: 'Try signing in once more',
	},
	minecraft_auth_rate_limited_3: {
		id: 'app.auth-error.minecraft_auth_rate_limited.step-3',
		defaultMessage:
			'If the same message appears, wait longer before retrying so the temporary limit can clear',
	},
	minecraft_auth_service_unavailable: {
		id: 'app.auth-error.minecraft_auth_service_unavailable.body',
		defaultMessage:
			"Minecraft's authentication service is returning a server error, so ModLEX App cannot finish signing you in right now.",
	},
	minecraft_auth_service_unavailable_0: {
		id: 'app.auth-error.minecraft_auth_service_unavailable.step-0',
		defaultMessage: 'Wait a few minutes and try signing in again',
	},
	minecraft_auth_service_unavailable_1: {
		id: 'app.auth-error.minecraft_auth_service_unavailable.step-1',
		defaultMessage:
			'Check <a href="https://support.xbox.com/xbox-live-status">Xbox Status</a> for current service issues',
	},
	minecraft_auth_service_unavailable_2: {
		id: 'app.auth-error.minecraft_auth_service_unavailable.step-2',
		defaultMessage:
			'Try signing in with the <a href="https://www.minecraft.net/en-us/download">official Minecraft Launcher</a> to confirm whether Minecraft sign-in is also affected there',
	},
	minecraft_auth_service_unavailable_3: {
		id: 'app.auth-error.minecraft_auth_service_unavailable.step-3',
		defaultMessage:
			'If the service is healthy and this keeps happening, contact support with the debug information below',
	},
	minecraft_auth_no_profile: {
		id: 'app.auth-error.minecraft_auth_no_profile.body',
		defaultMessage:
			'Minecraft services could not return a Java Edition profile for this account. This most often happens when the game was purchased recently, the Java profile has not finished being created, or the wrong Microsoft account is being used.',
	},
	minecraft_auth_no_profile_0: {
		id: 'app.auth-error.minecraft_auth_no_profile.step-0',
		defaultMessage:
			'Sign in with the <a href="https://www.minecraft.net/en-us/download">official Minecraft Launcher</a>',
	},
	minecraft_auth_no_profile_1: {
		id: 'app.auth-error.minecraft_auth_no_profile.step-1',
		defaultMessage: 'Launch Minecraft: Java Edition once from the official launcher',
	},
	minecraft_auth_no_profile_2: {
		id: 'app.auth-error.minecraft_auth_no_profile.step-2',
		defaultMessage: 'Wait up to an hour if the purchase or profile setup was recent',
	},
	minecraft_auth_no_profile_3: {
		id: 'app.auth-error.minecraft_auth_no_profile.step-3',
		defaultMessage:
			'Make sure you are using the Microsoft account that owns Minecraft. See <a href="https://support.modrinth.com/en/articles/9409136-finding-the-right-xbox-account">Finding the right Xbox account</a> for help',
	},
	minecraft_auth_no_profile_4: {
		id: 'app.auth-error.minecraft_auth_no_profile.step-4',
		defaultMessage: 'Try signing in to ModLEX App again',
	},
	minecraft_auth_network: {
		id: 'app.auth-error.minecraft_auth_network.body',
		defaultMessage:
			'ModLEX App could not connect to a Microsoft, Xbox, or Minecraft service needed for sign-in. This is usually caused by a local network, DNS, proxy, firewall, hosts file, VPN, or antivirus issue.',
	},
	minecraft_auth_network_0: {
		id: 'app.auth-error.minecraft_auth_network.step-0',
		defaultMessage: 'Restart ModLEX App and try signing in again',
	},
	minecraft_auth_network_1: {
		id: 'app.auth-error.minecraft_auth_network.step-1',
		defaultMessage: 'Check that your internet connection is working',
	},
	minecraft_auth_network_2: {
		id: 'app.auth-error.minecraft_auth_network.step-2',
		defaultMessage:
			'Allow ModLEX App through your firewall, antivirus, proxy, VPN, and hosts file rules',
	},
	minecraft_auth_network_3: {
		id: 'app.auth-error.minecraft_auth_network.step-3',
		defaultMessage:
			'Try a different network or temporarily disable VPN/proxy software if you use one',
	},
	minecraft_auth_network_4: {
		id: 'app.auth-error.minecraft_auth_network.step-4',
		defaultMessage:
			'If routing or DNS is the issue, a service like Cloudflare WARP can sometimes help',
	},
	minecraft_auth_connection_refused: {
		id: 'app.auth-error.minecraft_auth_connection_refused.body',
		defaultMessage:
			'ModLEX App could not connect to a Microsoft, Xbox, or Minecraft service needed for sign-in. This is usually caused by a local network, DNS, proxy, firewall, hosts file, VPN, or antivirus issue.',
	},
	minecraft_auth_connection_refused_0: {
		id: 'app.auth-error.minecraft_auth_connection_refused.step-0',
		defaultMessage: 'Restart ModLEX App and try signing in again',
	},
	minecraft_auth_connection_refused_1: {
		id: 'app.auth-error.minecraft_auth_connection_refused.step-1',
		defaultMessage: 'Check that your internet connection is working',
	},
	minecraft_auth_connection_refused_2: {
		id: 'app.auth-error.minecraft_auth_connection_refused.step-2',
		defaultMessage:
			'Allow ModLEX App through your firewall, antivirus, proxy, VPN, and hosts file rules',
	},
	minecraft_auth_connection_refused_3: {
		id: 'app.auth-error.minecraft_auth_connection_refused.step-3',
		defaultMessage:
			'Try a different network or temporarily disable VPN/proxy software if you use one',
	},
	minecraft_auth_connection_refused_4: {
		id: 'app.auth-error.minecraft_auth_connection_refused.step-4',
		defaultMessage:
			'If routing or DNS is the issue, a service like Cloudflare WARP can sometimes help',
	},
	minecraft_auth_age_verification: {
		id: 'app.auth-error.minecraft_auth_age_verification.body',
		defaultMessage:
			'Your Minecraft/Xbox Live account requires age verification to comply with UK regulations. You must complete this before signing in.',
	},
	minecraft_auth_age_verification_0: {
		id: 'app.auth-error.minecraft_auth_age_verification.step-0',
		defaultMessage:
			'Go to the <a href="https://www.minecraft.net/en-us/login">Minecraft Login</a> page and sign in',
	},
	minecraft_auth_age_verification_1: {
		id: 'app.auth-error.minecraft_auth_age_verification.step-1',
		defaultMessage: 'Follow the instructions to verify your age',
	},
	minecraft_auth_age_verification_2: {
		id: 'app.auth-error.minecraft_auth_age_verification.step-2',
		defaultMessage: 'Once verified, try signing in again',
	},
	minecraft_auth_age_verification_3: {
		id: 'app.auth-error.minecraft_auth_age_verification.step-3',
		defaultMessage:
			'For additional help, visit <a href="https://support.xbox.com/en-GB/help/family-online-safety/online-safety/UK-age-verification">UK age verification on Xbox</a>',
	},
	minecraft_auth_no_xbox_profile: {
		id: 'app.auth-error.minecraft_auth_no_xbox_profile.body',
		defaultMessage: "This account doesn't have an Xbox profile set up or doesn't own Minecraft.",
	},
	minecraft_auth_no_xbox_profile_0: {
		id: 'app.auth-error.minecraft_auth_no_xbox_profile.step-0',
		defaultMessage: 'Make sure Minecraft is purchased on this account',
	},
	minecraft_auth_no_xbox_profile_1: {
		id: 'app.auth-error.minecraft_auth_no_xbox_profile.step-1',
		defaultMessage:
			'Visit <a href="https://www.minecraft.net/en-us/login">Minecraft Login</a> and sign in',
	},
	minecraft_auth_no_xbox_profile_2: {
		id: 'app.auth-error.minecraft_auth_no_xbox_profile.step-2',
		defaultMessage: 'Complete Xbox profile setup if prompted',
	},
	minecraft_auth_no_xbox_profile_3: {
		id: 'app.auth-error.minecraft_auth_no_xbox_profile.step-3',
		defaultMessage: 'Once finished, try signing in again',
	},
	minecraft_auth_region_unavailable: {
		id: 'app.auth-error.minecraft_auth_region_unavailable.body',
		defaultMessage: "Xbox Live isn't available in your region, so sign-in is blocked.",
	},
	minecraft_auth_region_unavailable_0: {
		id: 'app.auth-error.minecraft_auth_region_unavailable.step-0',
		defaultMessage: 'Xbox services must be supported in your country before you can sign in',
	},
	minecraft_auth_region_unavailable_1: {
		id: 'app.auth-error.minecraft_auth_region_unavailable.step-1',
		defaultMessage:
			'Check <a href="https://www.xbox.com/en-US/regions">Xbox Availability</a> for supported regions',
	},
	minecraft_auth_adult_verification: {
		id: 'app.auth-error.minecraft_auth_adult_verification.body',
		defaultMessage: 'This account requires adult verification under South Korean regulations.',
	},
	minecraft_auth_adult_verification_0: {
		id: 'app.auth-error.minecraft_auth_adult_verification.step-0',
		defaultMessage: 'Visit <a href="https://www.xbox.com">Xbox</a> and sign in',
	},
	minecraft_auth_adult_verification_1: {
		id: 'app.auth-error.minecraft_auth_adult_verification.step-1',
		defaultMessage: 'Complete the identity verification process',
	},
	minecraft_auth_adult_verification_2: {
		id: 'app.auth-error.minecraft_auth_adult_verification.step-2',
		defaultMessage: 'Once finished, try signing in again',
	},
	minecraft_auth_underage: {
		id: 'app.auth-error.minecraft_auth_underage.body',
		defaultMessage: 'This account is underage and not linked to a Microsoft family group.',
	},
	minecraft_auth_underage_0: {
		id: 'app.auth-error.minecraft_auth_underage.step-0',
		defaultMessage:
			'Review the <a href="https://help.minecraft.net/hc/en-us/articles/4408968616077">Family Setup Guide</a>',
	},
	minecraft_auth_underage_1: {
		id: 'app.auth-error.minecraft_auth_underage.step-1',
		defaultMessage: 'Join or create a family group as instructed',
	},
	minecraft_auth_underage_2: {
		id: 'app.auth-error.minecraft_auth_underage.step-2',
		defaultMessage: 'Once finished, try signing in again',
	},
	minecraft_auth_banned: {
		id: 'app.auth-error.minecraft_auth_banned.body',
		defaultMessage: 'This account was suspended for violating Xbox Community Standards.',
	},
	minecraft_auth_banned_0: {
		id: 'app.auth-error.minecraft_auth_banned.step-0',
		defaultMessage:
			'Visit <a href="https://support.xbox.com">Xbox Support</a> and review the enforcement details',
	},
	minecraft_auth_banned_1: {
		id: 'app.auth-error.minecraft_auth_banned.step-1',
		defaultMessage: 'Submit an appeal if one is available',
	},
	minecraft_auth_restricted: {
		id: 'app.auth-error.minecraft_auth_restricted.body',
		defaultMessage: "This account is restricted and doesn't have permission to play online.",
	},
	minecraft_auth_restricted_0: {
		id: 'app.auth-error.minecraft_auth_restricted.step-0',
		defaultMessage:
			'Have a guardian sign in to <a href="https://account.microsoft.com/family/">Microsoft Family</a>',
	},
	minecraft_auth_restricted_1: {
		id: 'app.auth-error.minecraft_auth_restricted.step-1',
		defaultMessage: 'Update online play permissions',
	},
	minecraft_auth_restricted_2: {
		id: 'app.auth-error.minecraft_auth_restricted.step-2',
		defaultMessage: 'Once finished, try signing in again',
	},
	minecraft_auth_terms_not_accepted: {
		id: 'app.auth-error.minecraft_auth_terms_not_accepted.body',
		defaultMessage: "This account hasn't accepted Xbox's Terms of Service.",
	},
	minecraft_auth_terms_not_accepted_0: {
		id: 'app.auth-error.minecraft_auth_terms_not_accepted.step-0',
		defaultMessage: 'Visit <a href="https://www.xbox.com">Xbox</a> and sign in',
	},
	minecraft_auth_terms_not_accepted_1: {
		id: 'app.auth-error.minecraft_auth_terms_not_accepted.step-1',
		defaultMessage: 'Accept the Terms if prompted',
	},
	minecraft_auth_terms_not_accepted_2: {
		id: 'app.auth-error.minecraft_auth_terms_not_accepted.step-2',
		defaultMessage: 'Once finished, try signing in again',
	},
	minecraft_auth_xsts_rejected: {
		id: 'app.auth-error.minecraft_auth_xsts_rejected.body',
		defaultMessage:
			'Xbox services rejected the request to authorize this account for Minecraft services, but did not return a specific account restriction that ModLEX App recognizes.',
	},
	minecraft_auth_xsts_rejected_0: {
		id: 'app.auth-error.minecraft_auth_xsts_rejected.step-0',
		defaultMessage:
			'Sign in with the <a href="https://www.minecraft.net/en-us/download">official Minecraft Launcher</a>',
	},
	minecraft_auth_xsts_rejected_1: {
		id: 'app.auth-error.minecraft_auth_xsts_rejected.step-1',
		defaultMessage: 'Complete any prompts shown by Microsoft, Xbox, or Minecraft',
	},
	minecraft_auth_xsts_rejected_2: {
		id: 'app.auth-error.minecraft_auth_xsts_rejected.step-2',
		defaultMessage: 'Try signing in to ModLEX App again',
	},
	minecraft_auth_xsts_rejected_3: {
		id: 'app.auth-error.minecraft_auth_xsts_rejected.step-3',
		defaultMessage:
			'If the official launcher also fails, follow the error shown there or contact Xbox Support',
	},
})
