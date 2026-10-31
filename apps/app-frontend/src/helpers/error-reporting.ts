import type { App } from 'vue'
import type { Router } from 'vue-router'

// ===== MODLEX: Sentry (Modrinth-телеметрия крашей) полностью отключена —
// как и PostHog в analytics.ts. Сигнатура сохранена, чтобы не трогать main.js. =====
export function setupErrorReporting(_app: App, _router: Router): void {}
