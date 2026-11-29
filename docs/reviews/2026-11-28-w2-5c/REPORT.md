# Checkpoint W2.5c — lazy hash scratch (create regression removed)

- **Versão:** 1.0 — 2026-11-28 (America/Fortaleza).
- **Estado:** **implementado, revisado (t40 PASS) e publicado para integração na PR #44;
  não mergeado.** Branch `agent/w2-5-2026-11-28`; HEAD de base `92562eb` (head da PR #44) com
  o reparo W2.5c não commitado no momento da revisão.
- **Natureza:** resumo durável do W2.5c. Não declara W2 concluído, não faz alegação de
  FPS/G-PERF e não mergeia nada. W2.8 segue em revisão independente; W2.6 é opcional.
- **Não faz parte deste checkpoint:** W2.8 (movie policy) e W2.6 (render); `AppService::run`
  one-step continua pendente; `reap()` continua deferido ao W3.3.

## 1. Identidade e veredito

| Item | Valor |
|---|---|
| Base | `92562ebe8b6523155c27d37661896443ecd5abf1` (`92562eb`, W2.5b/PR #44) |
| Branch | `agent/w2-5-2026-11-28` |
| `sha256(git diff HEAD)` revisado (t40) | `14924f46092f7e23010326526ef84ea75805000f365f7c9b05bd63876d56fe2c` (1 arquivo, +20/−6) |
| Delta pós-revisão | t44 corrige o rustdoc de `scratch_buffer` (**somente comentário**; reconstrução de t39 + t44 comparada linha a linha: toda linha alterada é comentário; nenhum comportamento mudou) |
| Verdicto final | **t40 PASS**; L1/L2/L3 low absorvidos (L1 corrigido pelo t44; L2 hedge no ADR; L3 unidades neste resumo) |
| Evidência | `.research/consolidation-w2-2026-11-27/w2-5c/` (medições t39) e `w2-5c-review/` (revisão t40) |

## 2. Mudança

`MegadriveBackend.scratch` passa a ser criado vazio (`RefCell::new(Vec::new())`). O helper
`scratch_buffer()` reserva `STATE_SCRATCH_CAPACITY` (≈206 KB) no primeiro `state_hash` ou
`snapshot`; criação de máquina não paga mais a alocação. O escritor de layout continua único
(`write_state_fields`), o hash é feito in-place com `STATE_MAGIC` e a captura de snapshot
copia o corpo para o payload retido. Sem `unsafe`, sem lock; `RefCell` permanece `Send`
(não `Sync`). **Nenhum byte serializado mudou.**

## 3. Resultado medido (mediana; 3 rodadas A/B intercaladas t40 e foco t39)

Unidades explícitas: linhas "verified" são **amostras de 500 passos (ms)**; `service run
chunk` é **1 000 passos (ms)**; os demais são **µs por chamada**.

| Modo | base 70ac7fe | current 92562eb+W2.5c | razão |
|---|---:|---:|---:|
| machine-create | 2,75–2,83 µs | **2,56–2,68 µs** | **0,90–0,95** |
| hash-direct | 232,97–251,4 µs | 89,99–100,4 µs | **0,386–0,399** |
| backend-step-verified (amostra de 500 passos) | 120,7 ms | 46,96 ms | **0,389** |
| snapshot-capture | 259,07–283,9 µs | 95,85–100,8 µs | **0,355–0,370** |
| session-step-verified (amostra de 500 passos) | 48,45–51,94 ms | 46,70–50,04 ms | **0,963–0,964** |
| session-create | 306,3–329,1 µs | 412,3–439,3 µs | 1,335–1,346 |
| status | 5,10–4,87 µs | 6,25–6,61 µs | 1,225–1,357 |
| inspect | 3,46–3,20 µs | 4,73–4,81 µs | 1,367–1,503 |
| service run one-step chunk (1 000 passos) | 5,692–5,937 ms | 7,066–7,468 ms | 1,241–1,258 |
| service run 1 passo | 114,1 µs | 114,4 µs | 1,002 |
| bulk run_until (1 000 passos) | 154,2 µs | 147,9 µs | 0,959 |
| fork-current | 936,3 µs | 913,5 µs | 0,976 |

O ganho do W2.5b em hash direto/verificado/snapshot (**2,5–2,8×**) é **retido**; a criação de
máquina volta ao baseline (era 13,54 µs eager → 2,62–2,68 µs lazy; base 2,75 µs). O residual
de sessão/status/inspect/serviço fica em **1,22–1,50×** e é reproduzido de forma independente.

## 4. Atribuição do residual (sem causa única)

Uma sonda **sem scratch** (backend base + payload Arc) mediu: machine-create 2,68 µs,
hash-direct 240,7 µs, session-create 361,9 µs, status 6,34 µs, inspect 4,81 µs. Remover o
scratch **não** recupera session-create/status/inspect, então o residual **não é a alocação
do scratch**; ele acompanha o payload Arc/layout/codegen ou efeitos de medição. Como a sonda
remove o scratch **junto** com o refactor de serialização do W2.5b, ela **não isola uma causa
única** — Arc/layout ou codegen/measurement permanecem confundidos. Os números publicados no
W2.7 foram medidos na árvore **eager**; o W2.5c desloca `machine-create` de volta ao baseline,
e o residual de sessão/serviço está registrado no W2.7 e neste resumo, sem atribuição.

Reverter o scratch perderia os ganhos de 2,5–2,8× sem recuperar o residual; por isso o scratch
lazy é mantido. O one-step `AppService::run` continua **pendente explícito**, com as opções
A–D e o custo de 52× registrados no `docs/reviews/2026-11-28-w2-7-gperf/REPORT.md`.

## 5. Bytes, determinismo e testes

- Payload **206 261 B**, SHA-256 `4984f60e…`; state `6a8a8aa7…`; config `0b8501ea…`;
  `state_hash == hash("CFMDSTATE9" ++ payload[10..])` — idênticos ao golden pré-W2.5b.
- Suíte: `cargo test --workspace` exit 0 = **148 alvos, 1 681 passed, 0 failed, 1 pre-existing
  ignored**; `./scripts/check.sh` exit 0 (fmt/check/clippy/rustdoc `-D warnings`,
  `all quality gates passed`); `git diff --check` exit 0.
- Nenhum teste editado/apagado/afrouxado; nenhum `#[allow]`/`#[ignore]`/dependência/`unsafe`
  novo. Nenhum código W2.6/W2.8; nenhum merge/force push/issue.

## 6. Findings low do t40

- **L1 (low, corrigido pelo t44):** o rustdoc de `scratch_buffer` carregava o parágrafo do
  removido `state_body_bytes`; o t44 o substitui pelo texto correto de alocação lazy
  (somente comentário). A reconstrução do estado revisado t39 + t44 confirma que **nenhuma
  linha de comportamento mudou**; o commit desta publicação inclui o comentário do t44.
- **L2 (low, corrigido em docs):** a redação do ADR-0015 agora mantém o hedge
  "Arc/layout ou codegen/measurement", sem atribuir o residual a uma causa única.
- **L3 (low, corrigido neste resumo):** as linhas "verified" da tabela estão rotuladas como
  amostras de 500 passos (ms), não µs; a conversão para µs/passo seria 500× menor.
- Informativos: o campo `scratch`/doc de `state_hash` ainda dizem "reused" sem "lazy" (cosmético,
  coberto pela documentação durável); sem contador de alocador (exigiria `unsafe`), a evidência
  é tempo + minor faults; o relatório W2.7 untracked é de t38, não deste reparo.

## 7. Publicação

Um commit lógico nesta branch (**t39 código + t44 comentário rustdoc + docs**: ADR-0015,
execution-model, design, ESTADO/ROADMAP/plano, resumo W2.5c e relatório W2.7), push e
atualização da PR #44; **merge não autorizado**. O comportamento t39 revisado é preservado
byte a byte; o t44 acrescenta apenas comentário.
