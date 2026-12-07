# W2.7 — G1–G6 formal benchmark: backend, session, service and W2.5b effect

- **Versão:** 1.0 — 2026-11-28 (America/Fortaleza).
- **Árvore medida (current):** `.agents/worktrees/w2-5-2026-11-28`, branch
  `agent/w2-5-2026-11-28`, HEAD **`92562ebe8b6523155c27d37661896443ecd5abf1`** (head do
  PR #44, W2.5b; **não mergeado**).
- **Baseline A/B (pre-W2.5b):** commit **`70ac7fe5b4dfa358653caeabf07671a40e4956fb`**
  (`70ac7fe`, merge do PR #43), extraído com `git archive` para `/tmp/t38-base`.
- **Natureza:** evidência de medição. **Nenhum código/produto, doc de planning, teste, golden
  ou dependência foi alterado**; nada foi commitado/pushado. Este documento **não** declara um
  gate G-PERF aprovado e **não** faz alegação de FPS ou desempenho de jogo.
- **Host:** WSL2 (Linux 6.18.58.1-microsoft-standard-WSL2 x86_64), AMD Ryzen 9 7950X3D (8 vCPU
  visíveis), 30 GiB, glibc 2.39, rustc/cargo 1.100.0, release (`debug_assertions=0`), alocador
  de sistema, `LD_PRELOAD`/`MALLOC_ARENA_MAX` não definidos. Load average ≈2 durante a coleta
  (host compartilhado — ver §7).
- **Nota de atualização (2026-11-28, W2.5c):** as medições A/B deste relatório foram feitas
  na árvore **eager** (92562eb). O **W2.5c** (scratch lazy, publicado na mesma PR #44) restaura
  `machine-create` ao baseline (~2,6 µs vs 2,75 µs da base) e mantém os ganhos de
  hash/verificado/snapshot; o residual de `session-create`/`status`/`inspect`/serviço fica
  registrado no `docs/reviews/2026-11-28-w2-5c/REPORT.md`, **sem atribuição de causa única**
  (Arc/layout ou codegen/measurement). A metodologia G1–G6, a decomposição do serviço (52×) e as
  opções A–D não mudam.
- **Evidência bruta:** `.research/consolidation-w2-2026-11-27/w2-7/` (`harness-src/`,
  `run.sh`, `summarize.py`, `logs/run-1..15-{current,base}.log`, `logs/order.txt`,
  `logs/environment.txt`, `logs/diff-check.log`, `logs/driver-15b.log`, `summary.txt`).

## 1. Protocolo G1–G6 (como aplicado)

| Item | Aplicação |
|---|---|
| **G1 harness/workload identificado** | Harness aditivo, std-only, sem `unsafe`, fora do workspace (path deps), fonte com SHA-256 `a557666b…`. Workload fixo: `interrupt_rom(3)`, NTSC (`master_cycles_per_line=3420`), warmup 1 000 passos; contagens por modo na §3. Release, mesma máquina para A e B. |
| **G2 A/B intercalado** | Mesma fonte compilada contra as duas árvores; 15 rodadas alternando a ordem (ímpar current→base, par base→current; `logs/order.txt`). Cada rodada é um processo novo por árvore. O par serviço/bulk também é intercalado amostra a amostra dentro do mesmo processo. |
| **G3 p50 + p95** | Percentil nearest-rank dentro de cada rodada; a tabela reporta a **mediana entre rodadas**, o p95 agrupado e a faixa de p50/p95 entre rodadas. Amostras cruas em `logs/run-*.log`. |
| **G4 minor faults** | Delta do campo 10 de `/proc/self/stat` em volta de cada bloco medido, reportado como faults/op. (Sem contadores de alocador: exigiria `unsafe`.) |
| **G5 allocator mode** | Alocador de sistema glibc 2.39; `LD_PRELOAD` e `MALLOC_ARENA_MAX` não definidos; sem arena customizada. Registrado em `logs/environment.txt`. |
| **G6 caminho verificado medido** | `Backend::step_verified` e `SessionManager::step_verified`, `state_hash()` direto e via sessão, captura de snapshot, serialização/restore de checkpoint. O passo ordinário digest-free é medido separadamente. |

**Comando exato:**

```sh
cd .research/consolidation-w2-2026-11-27/w2-7 && ROUNDS=15 ./run.sh
# run.sh: git archive 70ac7fe -> /tmp/t38-base; build harness-current/base (release, offline,
# CARGO_TARGET_DIR em w2-7/); alterna `taskset -c 2` dos dois binários por 15 rodadas;
# summarize.py agrega p50/p95/faults; git diff --check no final.
```

O número histórico **~3,65M passos/s** aparece aqui apenas como throughput de passos
**digest-free do backend** — **não** é desempenho ponta-a-ponta de sessão, serviço, verificação
ou jogo.

## 2. Resultados por camada (15 rodadas; p50/p95 em segundos por amostra)

Cada amostra de `backend-step` = 10 000 passos; `backend-step-verified` = 500;
`session-step` = 20 000; `session-step-verified` = 500; os demais = 1 operação. "p50 med" é a
mediana entre rodadas do p50 de cada rodada.

| Modo | Árvore | p50 med (s) | p95 med (s) | p95 agrupado (s) | p50 por passo/op | ops/s med | faults/op |
|---|---|---:|---:|---:|---:|---:|---:|
| backend-step | current | 0,002721436 | 0,002947261 | 0,003366120 | 272,1 ns | 3 639 081 | 0,00516 |
| backend-step | base | 0,002841764 | 0,003004204 | 0,004277780 | 284,2 ns | 3 515 729 | 0,00516 |
| backend-step-verified | current | 0,054203292 | 0,057473979 | 0,059996565 | 108,4 µs | 9 075 | 0,0164 |
| backend-step-verified | base | 0,140124359 | 0,151500885 | 0,156822643 | 280,3 µs | 3 507 | 82,8096 |
| session-step | current | 0,005261972 | 0,005602288 | 0,006788011 | 263,1 ns | 3 712 730 | 0,00126 |
| session-step | base | 0,006021634 | 0,006606310 | 0,008373462 | 301,1 ns | 3 216 066 | 0,00298 |
| session-step-verified | current | 0,054467559 | 0,059016928 | 0,061214670 | 108,9 µs | 9 036 | 0,0000 |
| session-step-verified | base | 0,056813597 | 0,060704358 | 0,065395690 | 113,6 µs | 8 671 | 0,0200 |
| hash-direct | current | 0,000105649 | 0,000127923 | 0,000146155 | 105,6 µs | 8 729 | 2,640 |
| hash-direct | base | 0,000266018 | 0,000316915 | 0,000342538 | 266,0 µs | 3 663 | 67,280 |
| hash-session | current | 0,000105627 | 0,000121390 | 0,000129830 | 105,6 µs | 9 251 | 0,000 |
| hash-session | base | 0,000109593 | 0,000133795 | 0,000155971 | 109,6 µs | 8 542 | 2,040 |
| snapshot-capture | current | 0,000110416 | 0,000141616 | 0,000197225 | 110,4 µs | 7 784 | 4,600 |
| snapshot-capture | base | 0,000305777 | 0,000361072 | 0,000369736 | 305,8 µs | 3 205 | 84,240 |
| checkpoint-serialize | current | 0,000102453 | 0,000122527 | 0,000124922 | 102,5 µs | 9 476 | 0,080 |
| checkpoint-serialize | base | 0,000106797 | 0,000146988 | 0,000192924 | 106,8 µs | 8 595 | 2,040 |
| checkpoint-restore | current | 0,000118097 | 0,000247330 | 0,000249833 | 118,1 µs | 7 406 | 3,920 |
| checkpoint-restore | base | 0,000123330 | 0,000270948 | 0,000275574 | 123,3 µs | 7 176 | 4,440 |
| status | current | 0,000006977 | 0,000011483 | 0,000011321 | 6,98 µs | 131 468 | 0,000 |
| status | base | 0,000005320 | 0,000009306 | 0,000010011 | 5,32 µs | 166 703 | 0,000 |
| inspect | current | 0,000005211 | 0,000006500 | 0,000006846 | 5,21 µs | 176 340 | 0,000 |
| inspect | base | 0,000003521 | 0,000004604 | 0,000005763 | 3,52 µs | 269 034 | 0,000 |
| machine-create | current | 0,000015058 | 0,000026293 | 0,000032804 | 15,06 µs | 54 603 | 3,660 |
| machine-create | base | 0,000003109 | 0,000005958 | 0,000006002 | 3,11 µs | 191 762 | 0,980 |
| session-create | current | 0,000493285 | 0,000625649 | 0,000767482 | 493,3 µs | 1 839 | 152,15 |
| session-create | base | 0,000348960 | 0,000499491 | 0,000542639 | 349,0 µs | 2 614 | 100,50 |
| fork-current | current | 0,001143830 | 0,001581611 | 0,001606434 | 1,144 ms | 828 | 212,5 |
| fork-current | base | 0,001090344 | 0,001393414 | 0,001427572 | 1,090 ms | 882 | 214,1 |
| run-until-1step | current | 0,000007627 | 0,000012805 | 0,000012610 | 7,63 µs | 118 356 | 0,020 |
| run-until-1step | base | 0,000005731 | 0,000010119 | 0,000011158 | 5,73 µs | 149 819 | 0,020 |
| service-capabilities | current | 0,000010693 | 0,000014734 | 0,000016434 | 10,69 µs | 88 375 | 0,000 |
| service-capabilities | base | 0,000011614 | 0,000016110 | 0,000021050 | 11,61 µs | 79 373 | 0,000 |
| service-run-1step | current | 0,000132365 | 0,000160359 | 0,000175926 | 132,4 µs | 7 277 | 0,320 |
| service-run-1step | base | 0,000130003 | 0,000170293 | 0,000197745 | 130,0 µs | 7 269 | 1,000 |
| service-run-chunk (1 000 passos) | current | 0,008421051 | 0,008615451 | 0,011252697 | 8,42 µs/passo | 119 237 | 0,0032 |
| service-run-chunk (1 000 passos) | base | 0,006505663 | 0,006998225 | 0,009098546 | 6,51 µs/passo | 152 576 | 0,0102 |
| bulk-run-until (1 000 passos) | current | 0,000161713 | 0,000186965 | 0,000275054 | 161,7 ns/passo | 6 114 331 | 0,0032 |
| bulk-run-until (1 000 passos) | base | 0,000171127 | 0,000222857 | 0,000278683 | 171,1 ns/passo | 5 457 419 | 0,0102 |

**Leitura por camada (medianas):** backend ordinário ≈3,52–3,64M passos/s (≈272–284 ns);
sessão ordinária ≈3,2–3,7M/s (≈263–301 ns; ruído entre rodadas); backend verificado
≈9,1k/s (≈108 µs) na árvore W2.5b e ≈3,5k/s (≈280 µs) na base; sessão verificada ≈9,0k/s
(≈109 µs); hash direto ≈8,7k/s (105,6 µs) vs 3,7k/s na base; captura de snapshot ≈7,8k/s
(110,4 µs) vs 3,2k/s na base.

## 3. Serviço: o chunk de um passo e seu custo

| Métrica (mediana) | current (92562eb) | base (70ac7fe) |
|---|---:|---:|
| `session.run` chunk de 1 passo, por passo | **8,42 µs** (119 237 passos/s) | 6,51 µs (152 576 passos/s) |
| `run_until` em bloco, por passo | **0,162 µs** (6,11M passos/s) | 0,171 µs (5,46M passos/s) |
| razão chunk/bloco | **52,1×** | 38,0× |
| dispatch de `capabilities` (overhead fixo de request) | 10,69 µs | 11,61 µs |
| `session.run` com `steps=1` (request + 1 passo) | 132,4 µs | 130,0 µs |
| `run_until(1 passo)` direto na sessão | 7,63 µs | 5,73 µs |
| `status()` | 6,98 µs | 5,32 µs |

O custo por passo do serviço **não é hashing**: é o laço de lotes de um passo. Cada
`AppService::run` chama `Session::run_until(..., 1, ...)`; o laço de referência de
`run_batch_default` lê o tick/halt iniciais via `backend.status()` (mapas de registradores
alocados) e refaz o enquadramento por passo, com o dispatch JSON/autenticação/journal fixo
(~10,7 µs por request). `run_until(1 passo)` (7,6 µs) é quase todo `status()` (7,0 µs); o
resto do request de 1 passo (~132 µs) é o dispatch fixo e a resposta. O `bulk run_until`
amortiza esse custo em 1 chamada por 1 000 passos (0,162 µs/passo).

**Alternativas e custos (avaliados com estes números; nenhuma alteração feita aqui):**

- **A. Manter o chunk de um passo (estado atual):** prefixo exato em falha, mas ~8,4 µs/passo
  no serviço. Custo: throughput end-to-end ~0,12M passos/s contra ~6,1M do primitivo.
- **B. Eliminar o `status()` por lote:** o lote de 1 passo gasta ~7 µs em `status()`; alimentar
  tick/halt já conhecidos (do último outcome) ou usar um sinal barato evitaria a maior parte
  disso sem abandonar o prefixo exato. Exige mudança de contrato do primitivo (produto, fora
  deste task); benefício potencial ≈6–7 µs/passo (até ~2× no chunk atual).
- **C. Lotes maiores + contagem aplicada em erro:** usar `run_until(k)` e publicar o prefixo
  exato em caso de erro exige que o primitivo/`BackendError` reporte `performed` no caminho de
  erro (mudança de API; design W2.3 já prevê "a later primitive that reports the applied count
  on error can widen this chunk"). Benefício potencial: ~50× no laço (0,16 µs/passo), mantendo
  o contrato de prefixo. Custo: mudança de contrato + testes de regressão W3.
- **D. Lotes maiores sem contagem em erro:** rápido, mas perde o prefixo exato publicado em
  falha — incompatível com o contrato atual do serviço (não recomendado).
- **E. Deixar assíncrono/streaming:** fora de escopo (ADR-0016/W3.4), não avaliado aqui.

**Conclusão:** o one-step `AppService::run` permanece um **item pendente explícito** com
evidência quantificada (A–D). O próximo passo de engenharia é avaliar B (menor risco, mantém
prefixo) e, se a mudança de contrato for aprovada, C; sem isso, não há alegação de desempenho
end-to-end.

## 4. Efeito do W2.5b (A/B current × base, mesma fonte/host, 15 rodadas intercaladas)

| Modo | current p50 | base p50 | razão p50 (cur/base) | p95 (cur/base) | Efeito |
|---|---:|---:|---:|---:|---|
| hash-direct | 105,6 µs | 266,0 µs | **0,397** | 0,404 | hash direto ~2,5× mais rápido |
| backend-step-verified | 108,4 µs | 280,3 µs | **0,387** | 0,379 | passo verificado (inlined) ~2,6× |
| snapshot-capture | 110,4 µs | 305,8 µs | **0,361** | 0,392 | captura ~2,8× |
| hash-session | 105,6 µs | 109,6 µs | 0,964 | 0,907 | sessão ~4% |
| session-step-verified | 108,9 µs | 113,6 µs | 0,959 | 0,972 | sessão ~4% |
| checkpoint-serialize | 102,5 µs | 106,8 µs | 0,959 | 0,834 | ~4% |
| checkpoint-restore | 118,1 µs | 123,3 µs | 0,958 | 0,913 | ~4% |
| session-step (ordinário) | 263,1 ns | 301,1 ns | 0,874 | 0,848 | ruído/layout (sem mudança de caminho) |
| backend-step (ordinário) | 272,1 ns | 284,2 ns | 0,958 | 0,981 | inalterado dentro do ruído |
| fork-current | 1,144 ms | 1,090 ms | 1,049 | 1,135 | ~5–13% mais lento (ruído/checkpoint) |
| machine-create | 15,06 µs | 3,11 µs | **4,843** | 4,413 | ~+11,9 µs por máquina |
| inspect | 5,21 µs | 3,52 µs | **1,480** | 1,412 | ~+1,7 µs |
| status | 6,98 µs | 5,32 µs | **1,311** | 1,234 | ~+1,7 µs |
| session-create | 493,3 µs | 349,0 µs | **1,414** | 1,253 | ~+144 µs por sessão |
| run-until-1step | 7,63 µs | 5,73 µs | 1,331 | 1,265 | ~+1,9 µs (status + enquadramento) |
| service-run-chunk | 8,42 µs/passo | 6,51 µs/passo | 1,294 | 1,231 | ~+1,9 µs/passo (status por lote) |

**Faults/op (G4):** `backend-step-verified` 0,0164 (current) vs **82,81** (base);
`hash-direct` 2,64 vs 67,28; `snapshot-capture` 4,60 vs 84,24; `checkpoint-serialize` 0,08 vs
2,04; `checkpoint-restore` 3,92 vs 4,44; `machine-create` **3,66 vs 0,98**; `status`/`inspect`
0/0; `run-until-1step` 0,02/0,02. O ganho de hashing/snapshot é consistente com a remoção do
segundo enquadramento de ~206 KB; o custo em `machine-create`/`status`/`inspect` é consistente
com alocação antecipada do scratch e/ou efeitos de layout/codegen do struct/funções.

**Apples-to-apples:** a mesma fonte de harness foi compilada contra as duas árvores, no mesmo
host, em rodadas intercaladas. As árvores diferem pelo W2.5b (payload Arc + scratch) e pelos
docs/comentários do t31/L1/L2 (sem comportamento, conforme t34/t37); portanto o A/B mede o
efeito de bytes de produto + layout/codegen do W2.5b, não uma mudança funcional separável.
O PR #44 **não está mergeado**; a árvore base é o merge do PR #43.

## 5. Bytes e formatos

`payload_bytes` = **206 261**; `session_initial_state_payload_bytes` = 206 261;
`serialized_checkpoint_bytes` = **206 437**; `checkpoint_backend_payload_bytes` = 206 261 —
idênticos nas duas árvores. Nenhum formato persistido foi alterado por W2.5b.

## 6. Veredito G-PERF / limites

- **G1–G6 foram executados e registrados**; **não** há um "G-PERF gate pass": o protocolo do
  ADR-0015 é bloqueante apenas em **calibrated runner**, e este é um host WSL2 compartilhado
  (load average ≈2, 8 vCPU visíveis, sem isolamento de CPU/frequência). O resultado é
  **advisory**.
- **Sem alegação de FPS, gameplay, frame budget ou desempenho de jogo.** O número histórico
  ~3,65M passos/s segue rotulado como throughput de passos **digest-free do backend**, não
  end-to-end.
- **Ruído:** hosts compartilhado; p95 por rodada tem apenas 5 amostras (equivale ao máximo da
  rodada); as faixas de p50 entre rodadas chegam a ±10–30% em modos sensíveis a alocação. As
  razões robustas são as grandes (hash/snapshot ~2,5–2,9×; machine-create ~4,8×; status
  ~1,3×); diferenças de ±5–10% em passos ordinários estão dentro do ruído.
- **Sem contadores de alocador:** exigiriam `unsafe`; minor faults e bytes explícitos são o
  substituto, não uma contagem de alocações.
- **Fora de escopo:** W2.6 (render), W2.8 (movie policy), qualquer mudança de produto,
  dependência, `unsafe` ou allow/ignore. Nenhum desses foi tocado.

## 7. Recomendações

1. Tratar o `AppService::run` one-step como pendência explícita; avaliar primeiro a alternativa
   B (eliminar `status()` por lote) e, se a mudança de contrato for aprovada, a C (contagem
   aplicada em erro) — com testes e medição no W2.7 seguinte.
2. Investigar os custos do W2.5b em `machine-create` (+11,9 µs/máquina) e `status`/`inspect`
   (+1,7 µs cada) antes de qualquer alegação de ganho líquido: possível alocação antecipada do
   scratch (~206 KB por máquina) e efeito de layout; medir em runner calibrado e decidir se o
   scratch deve ser alocado sob demanda/capacidade exata.
3. Reexecutar o protocolo em runner calibrado (CPU fixa, frequência, sem carga concorrente)
   para que G-PERF possa ser bloqueante; até lá, este relatório é evidência advisory.
4. Manter a distinção histórica: ~3,65M passos/s é throughput de passos do backend
   digest-free; end-to-end o serviço está em ~0,12M passos/s e a sessão verificada em ~9k/s.

## 8. Evidência bruta

`harness-src/main.rs` (SHA-256 `a557666b…`), `harness-src/Cargo.toml.in`, `run.sh`,
`summarize.py`, `summary.txt`, `logs/environment.txt`, `logs/order.txt`,
`logs/run-1..15-current.log`, `logs/run-1..15-base.log`, `logs/driver-15b.log`,
`logs/diff-check.log` (exit 0), `harness-current/`, `harness-base/`, `target-current/`,
`target-base/`. Nenhum arquivo de produto foi editado; o worktree permaneceu limpo e
`git diff --check` saiu 0.
