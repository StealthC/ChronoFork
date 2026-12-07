# Checkpoint W2.8 — movie verification-policy metadata

- **Versão:** 1.0 — 2026-11-28 (America/Fortaleza).
- **Estado:** **implementado, revisado (t36 PASS) e publicado no PR #45 para avaliação;
  não mergeado.** Branch `agent/w2-8-2026-11-28`, agora rebasada por merge de `origin/main`
  em `2c9e9c7` (PR #44 integrado); os gates finais e o CI do PR #45 são a evidência de
  integração desta revisão.
- **Natureza:** resumo durável do W2.8. Não declara W2 concluído, não faz alegação de
  estabilidade/FPS e não mergeia nada. **W2.6** (render) é opcional e não foi iniciado;
  `AppService::run` one-step continua pendente; W2.5b/W2.5c e o relatório W2.7 estão
  **integrados em `2c9e9c7` (PR #44)**; W2.8 é este PR #45.

## 1. Identidade e vereditos

| Item | Valor |
|---|---|
| Base | `70ac7fe5b4dfa358653caeabf07671a40e4956fb` (`70ac7fe`, merge do PR #43) |
| Branch | `agent/w2-8-2026-11-28` |
| `sha256(git diff HEAD)` revisado (t36) | `e709a60bf374db416bbd71d18c9574ecc6920d4754041a45afc38d3b0d54080f` (6 arquivos, +322/−12) |
| Estado atual (t42) | `sha256(git diff HEAD)` = `f423a4cffd853a5d130786d7d35c6b2220877481264dbbe9ea7bd8e6ee8fef4c` (8 arquivos, +479/−21) |
| Revisão independente | **t36 PASS**, sem blocker/high/medium; lows L1–L4 |
| Reparo terminal | **t42** (L1–L4 + CLI v3), com gates próprios; não há revisão separada do t42 — os reparos foram verificados no código/testes e pelos gates |
| PR | #45 (aberto contra `main`, **merge não autorizado**; W2.8 pendente de revisão direcionada) |

## 2. Preservação de v1/v2 (evidência cross-tree)

| Formato | Bytes | SHA-256 | Estado |
|---|---:|---|---|
| v1 (`CFMOVIE1`) | **3369** | `b6b23b82…` | inalterado (fixture pinada + replay com `step_verified`) |
| v2 (`CFMOVIE2`) | **2412** | `04964202…` | inalterado (round-trip/determinismo) |

O probe independente do t36 gravou os mesmos filmes na árvore `main@70ac7fe` e na árvore W2.8
revisada e obteve comprimento/SHA-256 idênticos (`V1V2-BYTES-IDENTICAL`); nenhum byte v1/v2 é
reinterpretado, e os leitores v1/v2 continuam sendo os mesmos caminhos. A fixture v1 de 3369
bytes (`b6b23b82…`) e seus digests de replay seguem pinados e verdes.

## 3. v3: envelope e política

- `CFMOVIE3` = corpo v2 + **um byte de política** antes do movie id; `format=3`, `schema=2`,
  `policy=EveryStep` (`1`). `V3_FIXED_OVERHEAD = V2_FIXED_OVERHEAD + 1`.
- Provado no probe: corpo v3 é byte-idêntico ao corpo v2 para os mesmos campos (não ancorado e
  ancorado); `record_v3`/`record_v3_anchored` decodificam de volta para um `Movie` igual e
  `verify` reexecuta verde. `Movie::policy()` reporta `EveryStep` para v1/v2 (gravados por
  `step_verified`) e para v3.
- O formato foi bumpado porque a forma armazenada mudou; v1=1, v2=2, v3=3 têm magics e
  format-field distintos. Nenhum outro formato/schema/wire/persistência mudou.

## 4. Rejeições sem fallback

- Tag de política desconhecida (ex.: `2`) → `MovieError::UnsupportedPolicy { found, supported }`,
  **antes** de importar o checkpoint ou executar qualquer passo; não há fallback silencioso
  para `step`.
- v3 com `format` errado → `UnsupportedFormatVersion { found, supported }`; um magic v2
  envolvendo corpo v3 também é recusado (não aceito como v2).
- Coberto por `unsupported_movie_policy_is_rejected_without_fallback` e pelos casos de
  formato inválido.

## 5. Limite de gravação (t42 L1)

`Movie::validate_v3_step_count` usa `MAX_V2_STEPS = 2_000_000` e roda **antes de qualquer
trabalho** em `record_v3` e `record_v3_anchored` (assim como `record_v2` já fazia). Teste de
borda: 2 000 000 Ok / 2 000 001 `TooManySteps`; teste de integração com 2 000 001 inputs
recusa antes de executar um passo. Nenhuma gravação bem-sucedida pode devolver um filme que o
encoder rejeita.

## 6. Caminho de CLI v3 (t42)

`tas record --verification-policy every-step` usa `record_v3`/`record_v3_anchored`; valor
inválido falha com diagnóstico tipado. O teste `explicit_v3_policy_writes_an_every_step_movie`
verifica `movie_version=3`, `schema=2`, `CFMOVIE3`, tag `1`, política `EveryStep` decodificada,
`verify` e o diagnóstico inválido. **Sem a flag, o writer legado v1/v2 é inalterado** (v1
3369 B / v2 2412 B e todos os testes de TAS verdes). Editar uma gravação v3 via `tas edit`
continua não habilitado (fora do escopo); os caminhos de edição v1/v2 permanecem.

## 7. Testes e gates

- t35: 148 alvos, **1680 passed / 0 failed / 1 pre-existing ignored**.
- t42: 148 alvos, **1684 passed / 0 failed / 1 pre-existing ignored** (novos testes: borda do
  cap, v3 ancorado round-trip, CLI v3).
- Gates t42: `cargo fmt --check`, `cargo check --workspace`, `cargo clippy --workspace
  --all-targets -- -D warnings`, `cargo test --workspace`, `./scripts/check.sh` (incl
  rustdoc `-D warnings`, "all quality gates passed"), `git diff --check` — todos exit 0.
- Nenhum teste apagado/afrouxado; nenhum `#[allow]`/`#[ignore]`/dependência/`unsafe` novo.
  Nenhuma alteração W2.5b/Arc, W2.6, W2.7, wire ou docs/planning por t35/t42.

## 8. Lows do t36 e tratamento

- **L1 (corrigido):** cap de 2 000 000 validado no record time nos dois entry points v3.
- **L2:** a frase "Recordings are v3 now" não existe na árvore publicada (grep no base e no
  atual); `replay.rs` não é tocado pelo reparo e `Movie::record` permanece v1 (documentado).
  O relato do t42 menciona uma edição em `replay.rs` que não aparece no diff; **não há
  comentário falso remanescente** — registrado como discrepância informativa, sem efeito.
- **L3 (corrigido):** `MOVIE_POLICY_EVERY_STEP`, `V3_FIXED_OVERHEAD`,
  `V3_MOVIE_FORMAT_VERSION` são reexportados em `lib.rs`; os testes usam as constantes (sem
  `3` local).
- **L4 (corrigido):** `record_v3_anchored_round_trips_and_verifies` cobre 6 device frames,
  intervalo 2, 3 âncoras, formato/schema/política, `CFMOVIE3`, round-trip e verify.
- Informativos do t36: nenhum caminho de produção/CLI emitia v3 antes do t42 (agora o CLI
  emite com a flag); `tas edit` recusa v3 com `supported=1` (fora de escopo).

## 9. Escopo, política e limites

- **Sem política pública de estabilidade da API**; o contrato único ChronoFork e o MCP
  `2025-03-26` com `_meta` permanecem como estão. Formatos persistidos v1/v2/v3 são
  versionados e estritos.
- **Sem W2.5b/Arc, W2.6, W2.7 ou mudanças de wire** neste PR; **sem merge**.
- Evidência histórica v1/v2 (fixtures, hashes e ADR) **não** foi reescrita.
- **W2 não está completo**: W2.5b/W2.5c + W2.7 estão em **PR #44** (aberto, não mergeado);
  W2.6 é opcional e não iniciado; `AppService::run` one-step continua pendente. O PR #45
  foi atualizado por merge de `origin/main` (`2c9e9c7`, PR #44) preservando as duas
  entregas; a árvore final e o CI do PR são a evidência desta atualização.

## 10. Publicação

Um commit lógico nesta branch (código W2.8 t35+t42 + docs ADR-0015/execution-model/design +
este resumo + STATE/ROADMAP/plano), push e PR contra `main` com **merge não autorizado**;
CI reportado. Nenhum merge/force push/remoção de branch/issue.
