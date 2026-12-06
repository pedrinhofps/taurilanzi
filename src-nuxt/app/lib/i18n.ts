import type { WritableComputedRef } from 'vue'
import { createI18n } from 'vue-i18n'
import en from '../locales/en.json'
import es from '../locales/es.json'
import ptBR from '../locales/pt-BR.json'

export type Locale = 'es' | 'en' | 'pt-BR'
export const LOCALES: Locale[] = ['es', 'en', 'pt-BR']
const fallbackMessage: Record<Locale, string> = {
  en: 'Message unavailable',
  es: 'Mensaje no disponible',
  'pt-BR': 'Mensagem indisponível',
}

/** Keep in step with the locale the engine resolves. */
export function localeOf(tag: string | undefined): Locale {
  const normalized = tag?.trim().toLowerCase().replaceAll('_', '-').split(/[.@]/)[0]
  if (normalized === 'pt-br' || normalized?.startsWith('pt-br-')) return 'pt-BR'
  return normalized?.startsWith('es') ? 'es' : 'en'
}

let activeLocale = localeOf(typeof navigator === 'undefined' ? undefined : navigator.language)

export const i18n = createI18n({
  legacy: false,
  locale: activeLocale,
  fallbackLocale: 'en',
  messages: { es, en, 'pt-BR': ptBR },
  missing(locale) {
    if (locale !== 'en') return undefined
    return fallbackMessage[activeLocale]
  },
  missingWarn: import.meta.env?.DEV ?? false,
  fallbackWarn: false,
})

/** For code outside components: always the language shown now. */
export function t(key: string, values?: Record<string, unknown> | number): string {
  const global = i18n.global as unknown as { t: (key: string, values: Record<string, unknown> | number) => string }
  return global.t(key, values ?? {})
}

export function setLocale(locale: Locale) {
  activeLocale = locale
  ;(i18n.global.locale as unknown as WritableComputedRef<string>).value = locale
  if (typeof document !== 'undefined') {
    document.documentElement.lang = locale
  }
}
