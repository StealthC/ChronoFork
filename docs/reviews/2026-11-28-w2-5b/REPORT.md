# Checkpoint W2.5b — resumo durável

- **Versão:** 1.0 — 2026-11-28 (America/Fortaleza).
- **Estado:** **implementado, revisado e publicado para integração; não mergeado.** Branch
  `agent/w2-5-2026-11-28` sobre a base `70ac7fe5b4dfa358653caeabf07671a40e4956fb`
  (`70ac7fe`, merge do PR #43); o PR desta branch é aberto contra `main` e **o merge não está
  autorizado**. A avaliação/integração do dono é o próximo passo.
- **Natureza:** resumo durável do W2.5b (design W2-5b, escopo estreito). Não é uma nova fonte
  de verdade: escopo/capacidade continuam em
  [`docs/roadmap/milestones.md`](../../roadmap/milestones.md), as decisões nos
  [ADRs](../../adr/README.md) e o estado de execução em
  [`docs/planning/STATE.md`](../../planning/STATE.md) e
  [`docs/planning/ROADMAP.md`](../../planning/ROADMAP.md).
- **Não declara W2 concluído, M8 concluído nem desempenho de jogo.** W2.6 (opcional) não foi
  iniciado; W2.7 (G-PERF) e W2.8 (política de movie) são os próximos blocos; **W2 não está
  completo** e não há política pública de estabilidade da API.

## 1. Identidade e veredito

| Item | Valor |
|---|---|
| Base | `70ac7fe5b4dfa358653caeabf07671a40e4956fb` (`70ac7fe`, merge do PR #43) |
| Branch | `agent/w2-5-2026-11-28` |
| `sha256(git diff HEAD)` revisado (t34) | `40979a546e5b37c6c68acbcda84e021d7ea54aed2e58e6ae01339846d8d9eae8` (13 arquivos, +320/−206) |
| Verdicto de revisão final | **t34 PASS** (revisão independente; L1/L2 low corrigidos nesta publicação) |
| Baseline/evidência | `.research/consolidation-w2-2026-11-27/w2-5/BASELINE.md` (t32) e `w2-5b/t33-verify.log`; revisão em `w2-5b-review/` |
| Commits desta branch | `cbe6fbd` (t31 docs/status/L4, separado) + o commit W2.5b desta publicação |
| PR | aberto contra `main`; **merge não autorizado** |

## 2. O que mudou

- **Arc payload:** `BackendSnapshot.payload` é `Arc<Vec<u8>>`; `payload()` devolve `&[u8]` e o
  novo `payload_arc()` expõe o handle compartilhado. `new(..., impl Into<Arc<Vec<u8>>>)`
  mantém todos os call sites com `Vec` compilando. Igualdade (derivada) é por **valor** do
  conteúdo; nenhuma identidade de ponteiro entra em igualdade/hash de produto (`ptr_eq` só em
  testes). Clones de snapshot/checkpoint compartilham a alocação.
- **Scratch persistente:** `MegadriveBackend` reutiliza um `RefCell<Vec<u8>>` (limpo na
  entrada, `Send`, sem lock no caminho ordinário) e um único escritor de layout. `state_hash`
  escreve `STATE_MAGIC` + campos no scratch e faz hash in-place (sem segundo Vec de
  enquadramento de ~206 KB); `snapshot` usa o mesmo scratch para uma serialização e copia o
  corpo para o payload retido. Validação de restore continua no helper alocador.
- **Deferrals:** `Arc<BackendSnapshot>` para `Session::initial_state` fica **deferido** (com o
  payload compartilhado o clone restante é um bump de `Arc`); `reap()` **não** foi implementado
  e está deferido ao W3.3 (o baseline t32 não mediu ganho de performance W2.5; é primitive de
  segurança/manutenção). Nenhum código de W2.6/W2.7/W2.8 foi iniciado.

## 3. Bytes, golden e formatos

- Payload real do Mega Drive: **206 261 B**, SHA-256
  `4984f60e…`; state hash `6a8a8aa7…`; config hash `0b8501ea…` — os mesmos valores do baseline
  `70ac7fe`. O probe independente do t34 confirma
  `hash("CFMDSTATE9" ++ payload[10..]) == state_hash`.
- Payload/checkpoint serializados e formatos persistidos **inalterados** (payload/estado/config
  v9; movies v1/v2, TAS e snapshots intocados).
- Teste sintético `recorded_synthetic_digest_is_stable`: payload 285 B
  `0fd739ed…` / state `211edd40…`; registrado como **scaffold de uma única árvore** — a captura
  R2b cross-tree é procedimento do **W2.7** (nota de proveniência adicionada nesta publicação).

## 4. Testes e gates

- `cargo fmt --all -- --check`, `cargo check --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test --workspace`: exit 0, **148 alvos, 1681 passed, 0 failed, 1 ignored**
  (o `ignore` é o oráculo pré-existente).
- `./scripts/check.sh`: exit 0, inclui `RUSTDOCFLAGS="-D warnings" cargo doc --workspace
  --no-deps`; tail `==> all quality gates passed`.
- `git diff --check`: exit 0.
- Testes novos/renomeados: `payload_sharing_is_observable`,
  `payload_equality_is_value_equality_not_identity`,
  `payload_bytes_equal_across_the_arc_change`, `recorded_synthetic_digest_is_stable`; os dois
  testes de restore foram renomeados (`restore_round_trips_through_the_same_digest`,
  `restore_rejects_a_snapshot_from_another_program`) com as mesmas asserções. Nenhum teste
  apagado/afrouxado; nenhum `#[allow]`/`#[ignore]`/dependência/`unsafe` novo.
- Probe independente do t34 (crate path-dep, sem editar produto): **PROBE PASS** —
  clone compartilha alocação com igualdade de valor, snapshot reconstruído é value-equal mas
  não `ptr_eq`, e os bytes/hash batem com o baseline.

## 5. Resultado da revisão t34 e correções L1/L2

- **t34 PASS**, sem blocker/high/medium. Informativos registrados: I1 (nome de
  `payload_bytes_equal_across_the_arc_change` não diz "duas máquinas independentes"; cobertura
  já existe em outros testes), I2 (`payload_arc()` é acessor público usado por
  testes/observabilidade), I3 (o diff original misturava o delta t31; esta publicação separa
  os commits), I4 (redação de `Session::initial_state` no design).
- **L1 (low, corrigido):** a redação do ADR-0015 não afirma mais que "forks share bytes". O
  texto agora diz que **clones de registro** de snapshot/checkpoint compartilham a alocação;
  um fork continua restaurando o payload, produzindo um initial snapshot filho novo e
  serializando o registro em `adopt_snapshot` para medir o comprimento; o efeito líquido
  (incluindo a substituição do caminho direto de hash por codegen) é uma medição do **W2.7**.
  `execution-model` e o design receberam a mesma ressalva.
- **L2 (low, corrigido):** `recorded_synthetic_digest_is_stable` ganhou a nota de proveniência
  exigida pelo design (scaffold de uma única árvore; captura R2b cross-tree é W2.7).
  Nenhuma lógica/asserção de teste mudou.

## 6. Escopo, limites e política

- Sem W2.6/W2.7/W2.8; sem merge/force push/remoção de branch/issue.
- `AppService::run` continua compondo **lotes de um passo** para publicar o prefixo exato em
  falha; permanece item pendente de avaliação de custo/alternativas. O número histórico
  ~3,65M passos/s é throughput de passos de backend, não desempenho ponta-a-ponta; qualquer
  ganho do W2.5b é medido no W2.7 (sessão/serviço), não aqui.
- **Sem política pública de estabilidade da API.** O contrato único ChronoFork continua sendo a
  única wire; MCP permanece `2025-03-26` com `_meta` para metadado não-versionado; schema IDs e
  formatos persistidos preservados.

## 7. Publicação e pendências

- Dois commits nesta branch: (a) `cbe6fbd` — t31 docs/status/L4 (separado, como o t34 pediu);
  (b) o commit lógico do W2.5b (código + testes + ADR/execution-model/design + este resumo +
  correções L1/L2). Push e PR contra `main` com **merge não autorizado**; CI relatado.
- Pendências: integrar/avaliar o W2.5b; **W2.7** (G-PERF, medindo sessão/serviço) e **W2.8**
  (política de movie) são os próximos blocos; **W2.6** é opcional e não iniciado; one-step do
  `AppService::run` pendente. **W2 não está completo.**
