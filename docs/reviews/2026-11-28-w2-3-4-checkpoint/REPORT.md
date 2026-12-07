# Checkpoint W2.3/W2.4 — resumo durável

- **Versão:** 1.1 — 2026-11-28 (America/Fortaleza).
- **Estado:** **implementado e integrado em `main`.** O PR #43 foi mergeado pelo dono no
  commit de merge `70ac7fe5b4dfa358653caeabf07671a40e4956fb` (`70ac7fe`) e o CI pós-merge
  `46200534660` (`headSha 70ac7fe`, workflow `CI`) **concluiu com sucesso** em
  2026-11-28T23:15:26Z. A branch do checkpoint era `agent/w2-3-2026-11-27` sobre a base
  `cbba190`.
- **Nota de supersessão (2026-11-28, pós-merge `70ac7fe`):** o contrato único ChronoFork
  substituiu a matriz v1/v2; qualquer texto abaixo que descreva v1 e v2 como wires
  coexistentes é **histórico** (mantido como evidência/ADR), não uma promessa atual.
- **Natureza:** resumo durável para permanecer rastreável depois que o worktree de tarefa for
  removido. Não é uma nova fonte de verdade: escopo/capacidade continuam em
  [`docs/roadmap/milestones.md`](../../roadmap/milestones.md), as decisões nos
  [ADRs](../../adr/README.md) e o estado de execução em
  [`docs/planning/STATE.md`](../../planning/STATE.md) e
  [`docs/planning/ROADMAP.md`](../../planning/ROADMAP.md).
- **Não declara W2 concluído, M8 concluído nem desempenho de jogo.** W2.5/W2.7/W2.8 são os
  próximos blocos; W2.6 (opcional) não foi iniciado; a única wire ChronoFork é o contrato
  único; não há política pública de estabilidade da API; MCP `2025-03-26`/`_meta`
  (metadado não-versionado) e identificadores de schema/formatos persistidos são preservados.

## 1. Identidade e veredito

| Item | Valor |
|---|---|
| Base do checkpoint | `cbba190e201e6e8bae6a6de3239e5069479427cb` (`cbba190`) |
| Branch do checkpoint | `agent/w2-3-2026-11-27` |
| Merge final | **PR #43** mergeado em `main` no commit **`70ac7fe5b4dfa358653caeabf07671a40e4956fb`** (`70ac7fe`), owner merge em 2026-11-28 |
| CI pós-merge | run **`46200534660`** (`headSha 70ac7fe`, workflow `CI`): **success** (completed 2026-11-28T23:15:26Z) |
| Single-wire | commit `e94654eab6e18b7e3eaa61c5b76f48635fe665d7` (integrado no merge) |
| `sha256(git diff)` revisado | `ac32fb9d726b3f65d488412b27451229c345b1f2d2815080b9f897d0cb401b9b` (64 arquivos rastreados, +1738/−864; 9 arquivos novos bindados por SHA-256) |
| Commit de implementação | `60e5207556d7eaab04fa42db1605eef44e5af74d` |
| Vereditos finais | **t25 PASS** (W2.3/W2.4) e **t30 PASS** (contrato único); `t19`/`t23`/`t27` foram NEEDS_REVISION e não são citados como PASS |
| Evidência bruta (ignorada) | `.research/consolidation-w2-2026-11-27/{CHECKPOINT-W2-3-4.md,w2-3-4-verify/,w2-3-4-review/,w2-3-4-review-final/,repair-t22/,repair-t24/,t20/}` |

## 2. Escopo entregue

- **W2.3a:** `StepOutcome { tick, halted, verified }` (forma alvo, sem campo de digest; um
  doctest `compile_fail` fixa a remoção) e `VerifiedStepOutcome { tick, halted, state_hash }`
  como tipo distinto — o tipo é a garantia de verificação.
- **W2.3b:** `Backend::run_batch` como único primitivo de lote; gramática tipada de parada
  (`Pc`/`Memory`/`Event`/`Frame`/`Tick`, fase `PreStep`/`PostStep`, `StopSet` ≤4), precedência
  documentada (`cancelled > deadline > halted > stop_condition > completed`; entre condições
  `pc > memory > event > frame > tick`, depois valor, depois posição), `StopBudget`,
  `InputSequence` limitada, `VerificationPolicy`, `Session::run_until`/`run_cycles` e
  `RunRecord` (`k` + quadros explícitos, padding neutro implícito).
- **W2.3c:** `CancelToken` (`Arc<AtomicBool>`, sem lock no hot path) e `RunControl` (prazo
  absoluto de host imutável); host time só nos limites de passo; resultado cancelado/deadline é
  o prefixo determinístico exato.
- **W2.4a:** `Backend::status()` barato (`MachineStatus` com mapas CPU/device separados e
  limitados, sem digest nem cópia de RAM); `MachineInspection` sem `state_hash` e memória só
  sob janela explícita; `session.list` sem `inspect` por sessão; JSON v1 preservado.
- **W2.4b:** wire v2 **no servidor** com `performed`/`cycles`/`stop_reason` do primitivo de
  lote, v1 com a forma exata, versão desconhecida recusada **antes do dispatch** sem execução
  parcial, e MCP em `2025-03-26` (sem bump). `expected_tick` usa `status()` e mantém um único
  digest.

**Fora deste checkpoint:** W2.5 (buffers/`Arc`/`reap`), W2.6 (render opcional), W2.7 (G-PERF),
W2.8 (política de movie) e a promoção cliente/GUI de v2 (W3.6). W2 **não** está completo e v2 é
**servido, não promovido**.

## 3. Ciclo de revisão (honesto)

| Etapa | Veredito | Conteúdo |
|---|---|---|
| t18 | PASS com achados | verificação independente; F1 de documentação e notas menores |
| t19 | **NEEDS_REVISION** | C1 tick zero inventado no default; C2 cap de registro; C3 `kind`/`value` contraditórios; C4 `expected_tick` com dois digests; C5 teste cross-thread sem sincronização |
| t22 | reparo | C1–C5 corrigidos com testes |
| t23 | **NEEDS_REVISION** | C1b: motivo de controle vencedor podia apagar `halted`/tick autoritativos do passo |
| t24 | reparo | C1b corrigido, prioridade de motivos inalterada |
| t25 | **PASS (final)** | C1–C5/C1b resolvidos; probe independente 8/8; gates completos verdes; uma advisory low (margem de 200 ms do teste de deadline) |

`t19` e `t23` **não** passaram e não são citados como PASS.

## 4. Evidência executada nesta publicação

- Gates (todos exit 0): `fmt --check`, `check --workspace`, `clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace` = **148 alvos, 1682 passed, 0 failed, 1 ignored**
  (o `ignore` é o `oracle_harness` pré-existente), `./scripts/check.sh` (inclui rustdoc
  `-D warnings`; `==> all quality gates passed`), `git diff --check`.
- Suítes nomeadas verdes, incluindo `w2_control` 10 (C1/C1b/C5 incluídos), `sessions batch` 4,
  `w2_wire_v2` 3, `transport http` 27 (segurança), `cli serve_bind` 2.
- Probe independente do t25: **8/8**, incluindo o contraexemplo halt+cancel síncrono
  (`Cancelled`, `halted=true`, performed=1, cycles=10, tick=110).
- Equivalência: `final_tick=87052`, `final_state_hash=f41e97af…`,
  `serialized_checkpoint_bytes=206437`, `backend_payload_bytes=206261`,
  `restore_state_hash_matches=1` idênticos à base; demos byte-idênticos
  (`demo` 986 B `9b4dd564…`, `megadrive demo` 1994 B `e3098538…`, `gui run` 2842 B
  `d3abf57a…`); payload/estado/config **v9**, movies v1/v2 e TAS inalterados, MCP `2025-03-26`.
- Benchmark (release `bench_step`, `interrupt_rom(3)`, 5×10 000 passos, `taskset -c 2`):
  base ≈4,7 k passos/s (p50 ≈2,38 s/10 mil) vs checkpoint ≈3,65 M passos/s (p50 ≈0,0027 s;
  p95 ≈0,0028 s), mesmos tick/hash/checkpoint bytes. **Sem FPS/G-PERF/gameplay claim**; a base
  não imprime p95 (UNAVAILABLE) e a medição é de um host WSL2.

## 5. Caveats e limitações registradas

- **`AppService::run` em lotes de um passo:** composição com `Session::run_until` para publicar
  exatamente o prefixo aplicado quando um passo falha; é uma limitação de throughput
  documentada, não uma alegação de desempenho.
- **C1b preservado:** após cada passo o laço restaura tick/halt autoritativos antes de escolher
  o motivo de controle; a prioridade `cancelled > deadline > halted` não muda.
- **Advisory low do t25:** a margem de 200 ms do teste de deadline não é garantia universal de
  scheduler; o probe síncrono de cancelamento cobre a mesma lógica sem essa suposição.
- **Cobertura de políticas esparsas:** `EveryN`/`AtTick`/`OnDemand` foram provadas por probes
  do revisor, não por testes permanentes; adicionar regressões antes de futuros consumidores.
- **`durable`** ainda calcula um digest redundante após `SessionInspection` (follow-up menor).
- **GUI:** o decoder estrito aceita a folha v2 `cycles` (necessário porque os canais GUI já
  pedem v2); isso não implementa o probe/promoção W3.6.
- Não verificado: CI remoto/outros OS, gameplay comercial, G-PERF calibrado.

## 6. Pendências

W2.5 (buffers/`Arc`/`reap`), W2.6 (render opcional), W2.7 (G-PERF) e W2.8 (política de movie)
são os próximos blocos (W2.6 é opcional e não foi iniciado). A promoção cliente/GUI do
contrato único (sem selectors de versão) continua no W3.6. Nada disso foi iniciado; W2 não
está completo. As avaliações `AppService::run` one-step e a medição de overhead de
sessão/serviço no W2.7 permanecem pendências explícitas, e o número histórico ~3,65M passos/s
é throughput de passos de backend, não desempenho ponta-a-ponta.

## 7. Atualização 2.0 — contrato único ChronoFork (2026-11-28)

- **Estado:** a simplificação para um único contrato foi revisada de forma independente como
  **t30 PASS** (veredito final; o t27 anterior havia sido NEEDS_REVISION por documentação) e
  **integrada em `main`** no PR #43 (merge `70ac7fe`; CI pós-merge `46200534660` success).
  O commit de simplificação é `e94654eab6e18b7e3eaa61c5b76f48635fe665d7`, aplicado sobre
  `72494c7` na branch `agent/w2-3-2026-11-27` (o trabalho de implementação anterior foi
  `60e5207`). Diff revisado (antes do commit):
  `sha256 d8348bb6f22db273d44cba2d7b009083ee7144fae9bde09475e9992738dce4e2` (42 arquivos
  rastreados, +337/−1546, 2 arquivos novos de teste).
- **O que foi removido:** `ApiVersion`, o módulo `service/src/version.rs`, `WIRE_VERSION`, a
  projeção de resultado v1 e os envelopes/dispatch versionados (`dispatch_versioned`,
  `project_outcome`, `project_v1_result`, `to_json_versioned`,
  `to_canonical_bytes_versioned`), o cabeçalho `X-ChronoFork-API` e a recusa
  `unsupported_version`, `ErrorCode::UnsupportedVersion`/`TransportError::UnsupportedVersion`,
  o `version`/probe/`with_version`/`ensure_version` do `HttpClient` e o seletor de versão em
  `_meta` no MCP. `capabilities` não anuncia mais `api_version` e os envelopes de erro não têm
  `wire_version`.
- **Contrato resultante:** um único `AppService::dispatch`, uma única forma de resultado
  (incluindo `performed`/`cycles`/`stop_reason`, `state_hash`, revisão e `process_epoch`) e um
  único envelope de erro (`chronofork.error.v1` com `code`/`message`/`retryable`). Não foi
  adicionado alias, adaptador ou camada de projeção. **Não há política pública de estabilidade
  da API**; o contrato é interno ao serviço/transporte/CLI/GUI deste repositório.
- **Consumidores atualizados:** HTTP `/v1/ops`, `HttpClient`/`McpClient` tipados, MCP
  `tools/call`, CLI `api`/`mcp`/`gui` e canais locais/remotos + decodificadores estritos do GUI
  usam a mesma forma. No CLI local, apenas o campo operacional `process_epoch` é normalizado
  em comparações (ele difere entre processos), sem afrouxar asserções.
- **MCP e formatos preservados:** protocolo MCP continua `2025-03-26`; `_meta` continua aceito
  como metadado não-versionado (conteúdo ignorado, mas tipo não-objeto é rejeitado com
  `-32602`); identificadores de schema (`chronofork.error.v1`, `chronofork.capabilities.v1`,
  `.tokens.v1`, `.health.v1`, `.experiment.v1`, `.tools.v1`) permanecem; payload/estado/config
  continuam v9 (`CFMD68K9`/`CFMDSTATE9`/`CFMDCONF9`); movies v1/v2, TAS e snapshots não mudam.
- **Ciclo de revisão honesto:** t26 implementou a simplificação; **t27 NEEDS_REVISION** (M1
  comentários de consumidores ainda descreviam probe/seletor removidos; M2 rustdoc público do
  `ErrorCode` ainda documentava a versão removida; L1–L3 wording); **t29** reparou M1/M2/L1/L2
  (validação de `_meta` restaurada e testada) e as instâncias nomeadas de L3; **t30 PASS**
  confirmou os reparos, o contrato único e a preservação de MCP/schema/formatos, com um probe
  independente de **40/40** checagens e o caso `_meta` não-objeto rejeitado (`-32602`).
- **Residual low L4:** três comentários de módulo de teste ainda descrevem o antigo cabeçalho
  v2 (`crates/chronofork-service/tests/w3_control.rs:92`,
  `crates/chronofork-transport/tests/w3_concurrency.rs:10-12`,
  `crates/chronofork-transport/tests/w3_control.rs:16-18`). São documentação de teste sem
  efeito de comportamento; ficam registrados para uma limpeza futura (este checkpoint não
  altera testes).
- **Gates desta publicação (árvore revisada):** `cargo fmt/check/clippy` exit 0;
  `cargo test --workspace` exit 0 com **148 alvos, 1677 passed, 0 failed, 1 ignored**
  (o `ignore` é o oráculo pré-existente; a contagem cai 5 em relação a 1682 porque a cobertura
  só-de-versão foi removida e substituída pela cobertura do contrato único);
  `./scripts/check.sh` exit 0 (`all quality gates passed`, inclui rustdoc `-D warnings`);
  `git diff --check` exit 0.
- **Pendências:** W2.5–W2.8 continuam **não iniciados**; W3.6 (promoção cliente/GUI) não faz
  parte deste checkpoint; **W2 não está completo**; merge/force push/remoção de branch/issue
  não são autorizados nem executados.
