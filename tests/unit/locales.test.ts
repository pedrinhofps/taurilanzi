import { expect, test } from 'bun:test'
import type { Locale } from '../../src-nuxt/app/lib/i18n'
import { i18n, localeOf, setLocale, t } from '../../src-nuxt/app/lib/i18n'

function keys(messages: unknown, prefix = ''): string[] {
  if (typeof messages !== 'object' || messages === null) {
    return [prefix]
  }
  return Object.entries(messages).flatMap(([key, value]) => keys(value, prefix ? `${prefix}.${key}` : key))
}

const messages = i18n.global.messages.value as Record<'es' | 'en', unknown>

test('Spanish and English have the same messages', () => {
  const es = keys(messages.es).sort()
  const en = keys(messages.en).sort()
  expect(es.filter(key => !en.includes(key))).toEqual([])
  expect(en.filter(key => !es.includes(key))).toEqual([])
})

test('no message is empty', () => {
  for (const locale of ['es', 'en'] as const) {
    const empty = keys(messages[locale]).filter((key) => {
      const value = key.split('.').reduce<unknown>((node, part) => (node as Record<string, unknown>)?.[part], messages[locale])
      return typeof value === 'string' && !value.trim()
    })
    expect(empty).toEqual([])
  }
})

test('Brazilian Portuguese keeps the source keys, interpolation and plural branches', () => {
  const tables = i18n.global.messages.value as Record<Locale, unknown>
  const brazilian = tables['pt-BR']
  expect(keys(brazilian).sort()).toEqual(keys(tables.en).sort())
  const at = (table: unknown, key: string) => key.split('.').reduce<unknown>((node, part) =>
    (node as Record<string, unknown>)?.[part], table) as string
  const placeholders = (text: string) => [...text.matchAll(/\{([^}]+)\}/g)].map(match => match[1]).sort()
  for (const key of keys(tables.en)) {
    expect(at(brazilian, key).trim()).not.toBe('')
    expect(placeholders(at(brazilian, key))).toEqual(placeholders(at(tables.en, key)))
    expect(at(brazilian, key).split(' | ').length).toBe(at(tables.en, key).split(' | ').length)
  }
})

test('Brazilian system locale tags resolve to the complete UI locale', () => {
  for (const tag of ['pt-BR', 'pt_BR.UTF-8', 'PT-br', 'pt_BR@variant']) expect(localeOf(tag)).toBe('pt-BR')
  expect(localeOf('pt-PT')).toBe('en')
  expect(localeOf('es_MX')).toBe('es')
  setLocale('pt-BR')
  try {
    expect(t('editor.control.actions')).toBe('Ações do controle')
    expect(t('editor.control.press')).toBe('Pressionar')
    expect(t('editor.control.left')).toBe('Girar à esquerda')
    expect(t('editor.control.right')).toBe('Girar à direita')
    for (const table of Object.values(i18n.global.messages.value)) {
      expect(keys(table)).not.toContain('editor.control.release')
    }
    expect(t('dock.control.label', { kind: 'Botão', n: 2 })).toBe('Botão 2')
    expect(t('not.a.translation')).toBe('Mensagem indisponível')
  }
  finally {
    setLocale('es')
  }
})
