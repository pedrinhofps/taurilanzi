# Handoff — Taurilanzi with D200X support

## Objetivo e ambiente

The D200X passed 18/18 physical checks with the native CachyOS package, 16/16 with its AppImage and 31/31 on Windows. The 19 E2E suites passed on rerun. Another tester validated the original D200 on CachyOS, including sync. The settings and custom screensaver fixes below still need physical validation.

## Git e árvore de trabalho

- Branch `build/d200x-windows`, based on `d4f35b9`.
- The rebased checkpoints are `41fdf31` for native D200X, `071cbd5` for detection, `dfc47da` for UI and pt-BR, `35bbafe` for Linux packaging and `bfc8f0b` for the Windows installer. The first four were rewritten for author privacy with identical trees. Existing local tags and backups retain their original history.

## Arquitetura e decisões

- `src-tauri/` contém Rust e Tauri. `src/driver/watcher.rs` descobre dispositivos e `src/driver/ulanzi/` concentra conexão, protocolo e modelos. `src/engine/docks.rs` gerencia cadastros e migração. `src/engine/` despacha ações e plugins, e `src/config/` guarda as configurações.
- `src-nuxt/` contém Nuxt/Vue. A interface dos dispositivos, o editor e a sidebar ficam em `app/components/{dock,editor,shell}/`. O IPC Rust em `src-tauri/src/ipc/` gera `src-nuxt/app/ipc/bindings.ts` via Specta. Os testes TypeScript ficam em `tests/unit/` e o E2E WebdriverIO em `tests/e2e/`.
- D200 e D200X compartilham `2207:0019` e `DeviceInfo` (`0x0003`) pode devolver `D200` nas duas. Um nome explícito ou um serial previamente associado identifica a D200X imediatamente. Uma unidade desconhecida e ambígua inicia como D200 e migra ao primeiro relatório válido dos botões 15–16 ou encoders 17–19. A descoberta ignora o VID/PID transitório `18d1:d002`.
- Usa-se o serial do `DeviceInfo`, com o serial HID como alternativa. A migração altera o modelo no mesmo cadastro e preserva UUID, perfis, páginas, ações, configurações e instâncias de plugins. A sidebar lista as unidades conectadas, seleciona automaticamente quando há apenas uma e exibe espera sem hardware. Os cadastros offline ficam em Configurações → Dock. O rodapé usa o modelo identificado.
- As 13 teclas LCD ocupam os índices 0–12 e a tela horizontal usa o índice 13. A geometria LCD usada na validação foi preservada. Nos controles físicos, o editor e o engine usam `Key.actions` para pressionar, `double_press` para soltar, `long_press` para girar à esquerda e `second_state.actions` para girar à direita. Rotações são exclusivas dos encoders. A semântica das teclas da D200 foi preservada.
- No modo `action` de `ActionPicker.vue`, o filtro `!entry.plugin` de `actionEntries()` em `app/lib/actions/catalog.ts` excluía plugins dos controles físicos. O catálogo compartilhado passou a filtrar por capacidade, com persistência por evento e Property Inspector. Encoders Ulanzi recebem `dialdown`, `dialup` e `dialrotate`, com a direção no evento de rotação. Plugins de tecla elegíveis usam pares discretos de pressão e soltura. Controles sem LCD não recebem imagens.
- `keep_plugin_settings` resolve colisões de UUID antes de reutilizar configurações e recursos, limitando a herança à mesma instância na mesma tecla e evento. Os ajustes de teste e a correção de visibilidade de `Engine::key` fazem parte do checkpoint.

## Validação relatada no CachyOS

| Verificação | Resultado |
| --- | --- |
| Hardware D200X | Validados 13 LCDs, tela horizontal, dois botões, três encoders, brilho, ações nativas, plugins nos controles físicos e Property Inspector. |
| Detecção e persistência | **11 testes manuais aprovados**, incluindo detecção, seleção automática, sidebar, preservação dos perfis e configurações, identificação persistida e reconexão USB. |
| Polimento | O usuário aprovou visualmente a base e a representação dos controles no editor e validou a tradução pt-BR. |
| Rust, Clippy and formatting | 548 Rust tests passed, 10 intentionally ignored. Clippy passed without warnings. |
| Frontend | Testes TypeScript e typecheck aprovados. |
| E2E | 19 of 19 beta suites passed. |
| Installed package | Automatic detection, identity after restart, plugins, bundled Node.js and Python, and KDE integration passed. The user opted to keep the existing data without migration. |

## Post-installation fixes

- A valid initial IPC snapshot now marks the engine online independently of USB. State replies in flight cannot overwrite a newer event. Startup retries stop once a snapshot arrives, and listener or metadata failures are logged independently.
- Full pages, MCP page captures and screensavers use LCD targets. The partial hardware redraw already checked image sizes. The physical controls keep their event bindings and plugin actions.
- The display name is now **Taurilanzi**. The native package installs runtimes under `/usr/lib/taurilanzi-d200x`, and the AppImage keeps them under `usr/lib/Taurilanzi` inside the image. The executable, package name and data identifier stay the same.
- Opening or reloading the plugin store retries DNS failures from startup without blocking the engine. The SVG renderer uses bundled Inter when the configured generic sans-serif family cannot be resolved.

## Experimental Windows build

- `bun scripts/build-app.ts --d200x-windows --target x86_64-pc-windows-msvc` runs on Windows x64 and builds an unsigned current-user NSIS installer after fetching the pinned runtimes. The app remains **Taurilanzi**. Windows installer entries and shortcuts use **Taurilanzi D200X Beta** to avoid collisions with upstream. The beta opts out of `streamdeck:` registration.
- On the user's fork, push to `build/d200x-windows` to trigger the workflow. Manual dispatch is available once the workflow exists on the fork's default branch. Download the installer and SHA-256 from the run within 14 days. [PACKAGING.md](PACKAGING.md#experimental-windows-x64-installer)
- Windows Actions run `47680109011` passed typecheck, frontend and Rust tests, Clippy, NSIS packaging and artifact upload. The physical checklist covered both bundled runtimes, the Property Inspector, Spotify, sync, shortcuts, volume, persistence, startup, LCDs and all base controls. A D200X with ambiguous first identification could still need one base input on Windows.

## Findings from physical testing

- **BUG-001.** Reselecting a cropped screensaver could put a nested Vue proxy into the draft. The old shallow unwrap left it in the object passed to `structuredClone`, which failed before IPC. Settings now copy nested IPC values and retain the original asset, edited asset and crop.
- **BUG-002.** A high-detail panel PNG reproduced a preexisting archive alignment failure in `d4f35b9`. Archive preparation could block the USB worker and return through the same path as a HID write error, causing a logical disconnect. New imports become active on Apply. Firmware archives are prepared off the USB thread. The app skips impossible alignments and can send LCD images separately if the full archive cannot be streamed. A picture with no safe whole-panel archive still uses the previous firmware image when the app is away.
- **OBS-002.** The reported Windows reconnects remain unclassified. For the next reproduction, correlate the timestamp with the app's archive, HID read/write and reconnect messages and with Windows device events. Use a known-good cable and record whether each drop occurred on Apply, on trying or locking, or while idle. Keep raw logs and device identifiers private.

## Limitações e próximos passos

- An unknown D200X with an ambiguous label needs one base input. A unique stable serial is needed to reuse that identification after reconnection. A generic `DeviceInfo` reply does not identify subsequent removal of the base.
- Plugins de terceiros traduzem suas próprias interfaces. A página de conta na nuvem usa inglês para pt-BR. O inspector trata arquivo ausente, falhas detectáveis e timeout, com visibilidade limitada sobre erros internos de iframes de outra origem.

## Documentação de referência

- [AGENTS.md](AGENTS.md) reúne as convenções do Taurilanzi, incluindo os comandos de verificação. As [notas iniciais de hardware](../AGENTS.md) ficam no diretório pai.
- [TECHNICAL.md](../TECHNICAL.md) registra a análise e as referências do protocolo. Use este handoff e o código para o estado atual da implementação.
- [PROGRESS.md](../PROGRESS.md) registra o histórico de implementação e validação. [ROADMAP.md](../ROADMAP.md) acompanha o caminho até a beta. [AUDIT.md](../AUDIT.md) detalha o polimento, as regressões e os comandos de validação.
