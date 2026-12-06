# Handoff — Taurilanzi D200X Edition

## Objetivo e ambiente

Concluir o suporte nativo e plug-and-play à Ulanzi D200X no Taurilanzi, preservando a D200 original, os perfis e a integração de plugins. O ambiente de validação é o CachyOS com uma D200X física via USB. A versão planejada é `v0.3.0-d200x-beta`.

## Git e árvore de trabalho

- Branch `feat/d200x-native`, baseada em `origin/feat/multi-device` (`d4f35b9`).
- `dafeeac` (`v0.1.0-d200x-alpha`) implementou o suporte nativo, os controles físicos e os plugins nesses controles.
- `043dbf8` (`v0.2.0-d200x-alpha`, HEAD) implementou detecção automática e gerenciamento dos dispositivos conectados. A branch está dois commits à frente da referência local de acompanhamento. Ainda não há tag beta.
- Antes deste handoff, havia 52 arquivos rastreados modificados e nada no índice. O polimento visual, pt-BR, avisos localizados, correções de USB e plugins e suas regressões continuam na árvore de trabalho. Inclua na revisão os três arquivos novos já existentes: `src-nuxt/app/components/dock/PhysicalControlFace.vue`, `src-nuxt/app/locales/pt-BR.json` e `src-tauri/locales/pt-BR.json`.

## Arquitetura e decisões

- `src-tauri/` contém Rust e Tauri. `src/driver/watcher.rs` descobre dispositivos e `src/driver/ulanzi/` concentra conexão, protocolo e modelos. `src/engine/docks.rs` gerencia cadastros e migração. `src/engine/` despacha ações e plugins, e `src/config/` guarda as configurações.
- `src-nuxt/` contém Nuxt/Vue. A interface dos dispositivos, o editor e a sidebar ficam em `app/components/{dock,editor,shell}/`. O IPC Rust em `src-tauri/src/ipc/` gera `src-nuxt/app/ipc/bindings.ts` via Specta. Os testes TypeScript ficam em `tests/unit/` e o E2E WebdriverIO em `tests/e2e/`.
- D200 e D200X compartilham `2207:0019` e `DeviceInfo` (`0x0003`) pode devolver `D200` nas duas. Um nome explícito ou um serial previamente associado identifica a D200X imediatamente. Uma unidade desconhecida e ambígua inicia como D200 e migra ao primeiro relatório válido dos botões 15–16 ou encoders 17–19. A descoberta ignora o VID/PID transitório `18d1:d002`.
- Usa-se o serial do `DeviceInfo`, com o serial HID como alternativa. A migração altera o modelo no mesmo cadastro e preserva UUID, perfis, páginas, ações, configurações e instâncias de plugins. A sidebar lista as unidades conectadas, seleciona automaticamente quando há apenas uma e exibe espera sem hardware. Os cadastros offline ficam em Configurações → Dock. O rodapé usa o modelo identificado.
- As 13 teclas LCD ocupam os índices 0–12 e a tela horizontal usa o índice 13. A geometria LCD usada na validação foi preservada. Nos controles físicos, o editor e o engine usam `Key.actions` para pressionar, `double_press` para soltar, `long_press` para girar à esquerda e `second_state.actions` para girar à direita. Rotações são exclusivas dos encoders. A semântica das teclas da D200 foi preservada.
- No modo `action` de `ActionPicker.vue`, o filtro `!entry.plugin` de `actionEntries()` em `app/lib/actions/catalog.ts` excluía plugins dos controles físicos. O catálogo compartilhado passou a filtrar por capacidade, com persistência por evento e Property Inspector. Encoders Ulanzi recebem `dialdown`, `dialup` e `dialrotate`, com a direção no evento de rotação. Plugins de tecla elegíveis usam pares discretos de pressão e soltura. Controles sem LCD não recebem imagens.
- `keep_plugin_settings` passou a resolver colisões de UUID antes de reutilizar configurações e recursos, limitando a herança à mesma instância na mesma tecla e evento. Antes da correção de produção, o usuário corrigiu manualmente o cenário de teste que reutilizava o UUID de uma tecla. Também corrigiu `E0624` deixando `Engine::key` como `pub(super)` em `engine/runtime.rs`. Preserve essas correções e os ajustes manuais de testes presentes no diff.

## Validação relatada no CachyOS

| Verificação | Resultado |
| --- | --- |
| Hardware D200X | Validados 13 LCDs, tela horizontal, dois botões, três encoders, brilho, ações nativas, plugins nos controles físicos e Property Inspector. |
| Detecção e persistência | **11 testes manuais aprovados**, incluindo detecção, seleção automática, sidebar, preservação dos perfis e configurações, identificação persistida e reconexão USB. |
| Polimento | O usuário aprovou visualmente a base e a representação dos controles no editor e validou a tradução pt-BR. |
| Rust, Clippy e formatação | Testes Rust, Clippy e verificação de formatação aprovados. |
| Frontend | Testes TypeScript e typecheck aprovados. |
| E2E | **14 suítes aprovadas e 5 com falhas** em `actions`, `devices`, `profiles`, `cloud` e `store`. |

O ambiente do E2E estava sem `zip`. O código de `cloud.e2e.ts` e `store.e2e.ts` chama `/usr/bin/zip` diretamente para criar os fixtures. A ausência da ferramenta impede essa preparação. Ainda falta conferir se há outras falhas nessas suítes e diagnosticar `actions`, `devices` e `profiles`. Nenhuma suíte foi reexecutada para este handoff.

## Limitações e próximos passos

- Uma D200X ambígua e sem cadastro precisa de um primeiro evento da base. Sem serial único e estável, a associação na reconexão não é garantida. Um `DeviceInfo` genérico não sinaliza a remoção posterior da base. A compatibilidade com a D200 original deve continuar coberta por regressões. Este handoff não registra nova validação física com a D200.
- Plugins de terceiros traduzem suas próprias interfaces. A página de conta na nuvem usa inglês para pt-BR. O inspector trata arquivo ausente, falhas detectáveis e timeout, com visibilidade limitada sobre erros internos de iframes de outra origem.
- Disponibilizar `/usr/bin/zip` no ambiente de validação e diagnosticar as cinco suítes. Verificar logs e fixtures antes de ajustar testes ou implementação. Executar o E2E completo no CachyOS com `bun run e2e`, usando o isolamento de dados do repositório.
- Com os resultados revistos, preservar o diff completo e salvar o checkpoint e a tag `v0.3.0-d200x-beta` quando autorizado. Em seguida, empacotar no CachyOS e documentar instalação, versão, resultados e limitações.
- Manter o firmware, a geometria LCD e a compatibilidade com D200. Preservar configurações, perfis e manifestos de plugins do usuário. Manter as dependências fixadas e evitar `cargo clean`. Esta transferência não autoriza implementar, testar, compilar, instalar dependências, empacotar, criar commits ou publicar.

## Documentação de referência

- [AGENTS.md](AGENTS.md) reúne as convenções do Taurilanzi, incluindo os comandos de verificação. As [notas iniciais de hardware](../AGENTS.md) ficam no diretório pai.
- [TECHNICAL.md](../TECHNICAL.md) registra a análise e as referências do protocolo. Use este handoff e o código para o estado atual da implementação.
- [PROGRESS.md](../PROGRESS.md) registra o histórico de implementação e validação. [ROADMAP.md](../ROADMAP.md) acompanha o caminho até a beta. [AUDIT.md](../AUDIT.md) detalha o polimento, as regressões e os comandos de validação.
