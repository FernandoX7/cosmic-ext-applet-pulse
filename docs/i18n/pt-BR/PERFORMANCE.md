<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Copyright (C) 2026 Fernando Ramirez -->

# Pulse (`cosmic-ext-applet-pulse`) — Auditoria de Desempenho e Endurecimento de Release

<p align="center">
  <a href="../../PERFORMANCE.md">English</a> |
  <a href="../de/PERFORMANCE.md">Deutsch</a> |
  <a href="../es/PERFORMANCE.md">Español</a> |
  <a href="../fr/PERFORMANCE.md">Français</a> |
  <a href="../it/PERFORMANCE.md">Italiano</a> |
  <a href="../ja/PERFORMANCE.md">日本語</a> |
  <a href="../ko/PERFORMANCE.md">한국어</a> |
  <a href="../pl/PERFORMANCE.md">Polski</a> |
  <strong>Português (Brasil)</strong> |
  <a href="../ru/PERFORMANCE.md">Русский</a> |
  <a href="../zh-Hans/PERFORMANCE.md">简体中文</a>
</p>

Este documento registra a auditoria de desempenho, syscalls, vazamentos de memória/threads e resiliência do **Pulse v0.1.0** (`cosmic-ext-applet-pulse`), realizada ao vivo em produção no Pop!_OS COSMIC 26.04. Cada número abaixo foi medido empiricamente em hardware real dentro do `cosmic-panel`; nada é estimado ou extrapolado.

---

## 1. Hardware de teste, SO e ambiente de compilação

| Componente | Valor verificado |
| :--- | :--- |
| **Sistema** | System76 Bonobo WS |
| **CPU** | Intel® Core™ Ultra 9 275HX (24 núcleos / 24 threads) |
| **iGPU** | Intel Arrow Lake-S Graphics (`0000:00:02.0`, `i915`) |
| **dGPU** | NVIDIA GeForce RTX 5090 Laptop GPU (`0000:02:00.0`, driver `595.104.02`, PCI runtime PM `active` / `control=on`) |
| **Memória** | 188 GiB DDR5 RAM + 91 GiB Swap / ZRAM (`zram0`) |
| **Tela** | Sharp `LQ180D1JW01` (`eDP-2`, `3840×2400 @ 120.000 Hz`, **escala HiDPI de 200%**) |
| **SO e kernel** | Pop!_OS 26.04 LTS (`resolute`), Linux `7.2.15-76070215-generic` (`HZ=100` `USER_HZ`) |
| **Painel** | `cosmic-panel 1.12.0~1796686839~26.04~5e11c96` |
| **Toolchain** | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| **Pins de GUI / Runtime** | `libcosmic 1.0.0` e `cosmic-config 1.0.0` @ `3479b2fdd44c91d573628afd28888beefbb62ddc` (renderizador por software `tiny-skia`, zero `wgpu`), `tokio 1.54.1` (`TOKIO_WORKER_THREADS=1`), `zbus 6.6.0` (somente Tokio), `nvml-wrapper 0.13.0`, `accesskit_unix 0.18.0` @ `6c20249` |
| **Alocador / Proteções de runtime** | `mallopt(M_ARENA_MAX, 2)` na inicialização, `malloc_trim(0)` ao fechar o painel flutuante, `TOKIO_WORKER_THREADS=1` |

### Auditoria do binário de release (`cargo build --release -p cosmic-ext-applet-pulse`)

Compilado com `[profile.release]` do workspace: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` (`clang + mold` em x86_64).

| Métrica | Linha de base pré-endurecimento (`99d013f`) | Release final (`86c0533`) | Delta |
| :--- | :--- | :--- | :--- |
| **Tamanho em disco (stripped, com i18n Fluent)** | `21,453,792` B (`20.46 MiB`, 1,268 chaves) | **`21,491,552` B (`20.50 MiB`, 1,276 chaves)** | `+37,760 B` (`+0.18%`) |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,894,010` B | **`20,931,097` B** | `+37,087 B` (`+0.18%`) |
| **ELF `data` (`size`)** | `555,736` B | **`556,472` B** | `+736 B` (`+0.13%`) |
| **ELF `bss` (`size`)** | `11,108` B | **`11,476` B** | `+368 B` (`+3.3%`) |
| **Formato do binário (`file`)** | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | `ELF 64-bit LSB pie executable, x86-64, dynamically linked, stripped` | Idêntico |
| **SHA-256** | `c99e130b03f96638a2eaf6e7dc1a5d59cc5686d90b01f4ed680467bbe653a9a3` | `2a90f97f4e95ff479fdf4cbba5be31c2eb744edc774e143a32aa1274b7a6ecc3` | — |
| **`.deb` nativo (`cargo-deb`)** | — | **`6,370,004` B (`6.07 MiB`)**, `Depends: libc6, libxkbcommon0` | Verificado (`dpkg-deb -I/-c`) |
| **Bibliotecas dinâmicas compartilhadas (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | **`libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`** (**zero** `libvulkan`, **zero** `libEGL`/`libGL`, **zero** vinculação direta a `libnvidia-ml`) | Zero novas deps |

> **Observação sobre o tamanho do binário:** Apesar de adicionar todo o motor de orçamento de espaço do painel (`pulse_config::budget`), a interface do Estúdio de espaço da barra superior (selos `Oculto — sem espaço`, medidor de orçamento ao vivo, cartões de largura das predefinições), invalidação seletiva quantizada de `TabChartCaches`, liberação instantânea dos FDs por núcleo em `PackageOnly` (`86c0533`) e 8 novas chaves Fluent, o compartilhamento de primitivas de estilo (`widgets/primitives.rs`), o despacho unificado `ChartProgram` e `.sort_unstable_by` mantiveram o crescimento líquido do release em **`+36.9 KiB` (`+0.18%`)**. Todas as medições completas ao vivo de ociosidade/`strace`/20×/painel flutuante aberto abaixo foram registradas em `5e87307`, e a queda instantânea pós-fechamento de `114 → 83` FDs foi verificada diretamente em 5 ciclos ao vivo em `86c0533`. Para a internacionalização subsequente em 11 idiomas da Onda 1 e a pegada de release pós-`DeviceCapabilities` (`22,417,632` B / `21.38 MiB` de binário, `6,537,296` B / `6.23 MiB` `.deb`, `14,289` chaves validadas / `1,299` por idioma) e auditoria ao vivo de ociosidade fechada em `de_DE.UTF-8`, consulte a [Seção 9](#9-internacionalização-em-11-idiomas-e-impacto-de-devicecapabilities-no-release).

---

## 2. Resumo executivo — Orçamento alvo vs. resultados medidos ao vivo (`5e87307`)

| Categoria de auditoria | Orçamento alvo | Resultado medido ao vivo (`5e87307`) | Status |
| :--- | :--- | :--- | :---: |
| **Threads ocioso fechado (sem GPU / RTD3)** | `<= 8` threads (`TOKIO_WORKER_THREADS=1`) | **`8` threads** (`8` mín. / `8` máx. em 120 s) | APROVADO |
| **Threads ocioso fechado (NVML D0 ativa)** | Documentar delta exato em D0 ativa | **`9` threads** (`+1` thread `cuda0000b00002d` do driver NVIDIA) | APROVADO |
| **RSS ocioso fechado (sem GPU / RTD3)** | `< 30 MiB` (`< 30.7 MB`) | **`29.16 MiB`** (`29,856 kB` VmRSS; **`24.91 MiB` PSS**; `6.06 MiB` Anon; `360 kB` Shmem; `55` FDs) | APROVADO |
| **RSS ocioso fechado (NVML D0 ativa)** | Documentar delta exato em D0 ativa | **`49.24 MiB`** (`50,424 kB` VmRSS; `44.78 MiB` PSS; `+20.09 MiB` de delta do driver NVIDIA; `464 kB` Shmem; `74` FDs) | APROVADO |
| **Prova zero-NVML para GPU oculta por espaço** | Indicador de GPU ativado porém oculto carrega `0 kB` de NVML | **`0` mapeamentos `.so` NVIDIA/CUDA (`0 kB`)**, **`8` threads**, `28.44 MiB` RSS (`24.12 MiB` PSS), `42` FDs | APROVADO |
| **CPU ocioso fechado (120 s, sem GPU)** | `< 0.5%` de 1 núcleo | **`0.0833%`** de 1 núcleo (`10` ticks em `120.001 s` — **`-23.1%`** vs. linha de base de `0.1083%`) | APROVADO |
| **CPU ocioso fechado (120 s, NVML D0 ativa)** | `< 0.5%` de 1 núcleo | **`0.1083%`** de 1 núcleo (`13` ticks em `120.001 s` — **`-13.4%`** vs. linha de base de `0.1250%`) | APROVADO |
| **Política de threads do `zbus 6`** | Zero threads `async-io` / `blocking` do `zbus 6` | **Verificado via `Cargo.lock` + `strace`**: `zbus 6.6.0` é estritamente somente Tokio; o único par `async-io` + `blocking-1` pertence ao `a11y` upstream do `libcosmic` (`accesskit_unix@6c20249` → `zbus 5.19.0`) | APROVADO |
| **Chamadas `execve` de subprocessos de telemetria** | `0` subprocessos de telemetria no `strace` | **`0`** em `62.67 s` no Caso A e `32.64 s` no Caso B em regime permanente (`0` subprocessos de telemetria durante todo o ciclo de vida) | APROVADO |
| **Loops `timerfd` de redesenho de alta frequência** | Zero loops `timerfd` de 10–30 ms | **`0`** chamadas `timerfd_settime` em `62.67 s` no Caso A e `32.64 s` no Caso B em regime permanente | APROVADO |
| **Prova de vazamento 20× abrir/fechar painel flutuante** | `0` vazamentos de threads/SHM/FDs; queda instantânea de FDs e `malloc_trim(0)` | **20/20 verificados (`5e87307`) + verificação pontual 5/5 de queda instantânea de FDs (`86c0533`)**: `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, **`114 → 83` FDs imediatamente em `+0.3 s`** (`0` snapshots transitórios de `107`), `~12.2 MiB` liberados por fechamento | APROVADO |
| **CPU com painel flutuante aberto (440 px @ 200% HiDPI)** | Medição honesta ao vivo em todas as visualizações | **`2.53%`** Resumo (`-11.8%` vs. `2.87%`), **`1.00%`** Pausado (`0.25%` UI), **`0.58%–3.00%`** nas 7 abas (**GPU `-31.6%`**, **Discos `-46.4%`**, **Energia `-30.1%`**, **Memória `-13.0%`**), **`0.60%`** Configurações | APROVADO |
| **Teste de tortura P0 de estouro e orientação do painel** | Zero travamentos, falhas ou erros de popup no `cosmic-panel` | **100% APROVADO**: todas as 5 predefinições + 8 módulos em fonte Grande (`1,511/540 px · 6 hidden`) + `Top→Left→Bottom→Right→Top` com Configurações abertas; PID do painel inalterado `3710690`, `0` erros de log de popup | APROVADO |
| **Estresse: troca rápida de tema / orientação / RON corrompido** | Zero falhas, zero pânicos, zero vazamentos de threads/FDs | **Todos APROVADOS**: 25 trocas de tema COSMIC, 8 trocas de orientação de painel, recuperação de RON corrompido na partida a frio e recarga a quente | APROVADO |

---

## 3. Auditoria de 120 segundos ocioso com painel fechado

Foram registradas duas janelas limpas de 120 segundos em ociosidade dentro do `cosmic-panel` ao vivo, na cadência padrão de `2000 ms` com painel fechado (`closed_poll_ms = 2000`) e zero atividade sintética de mouse/teclado:

- **Caso A (Barra superior sem GPU):** `PerformancePro` com os indicadores de CPU (minigráfico + temp. do pacote), Memória (% + barra) e Rede ativos — indicador de GPU omitido para que `PollMask` exclua `GPU_NVML` e `libnvidia-ml.so.1` nunca seja aberta via `dlopen`. Representa sistemas sem GPU NVIDIA dedicada ativa ou notebooks híbridos com a dGPU suspensa em PCI D3cold.
- **Caso B (GPU NVIDIA em D0 ativa):** Configuração padrão de fábrica `PulseConfig::default()` (`PerformancePro`: CPU + GPU + Memória + Rede) no Bonobo WS com a RTX 5090 Laptop GPU mantida em PCI D0 ativa (`runtime_status = active`).

### Comparação de memória, threads, FDs e CPU em 120 s (`5e87307`)

| Métrica | Caso A: Sem GPU (`PID 3885161`) | Caso B: NVML D0 ativa (`PID 3886162`) | Delta NVML D0 ativa | Linha de base pré-endurecimento (Caso A / Caso B) |
| :--- | :---: | :---: | :---: | :---: |
| **Duração da auditoria** | `120.001 s` | `120.001 s` | — | `120.001 s` / `120.002 s` |
| **CPU ociosa em 120 s (1 núcleo)** | **`0.0833%`** (`10` ticks: `5u` + `5s`) | **`0.1083%`** (`13` ticks: `6u` + `7s`) | `+0.0250%` | `0.1083%` (**`-23.1%`**) / `0.1250%` (**`-13.4%`**) |
| **Trocas de contexto da thread principal / s** | `2.22 /s` (`250` vol, `17` nonvol) | `2.22 /s` (`257` vol, `9` nonvol) | `0.00 /s` | *(linha de base anterior somava todas as threads: `10.86` / `11.22 /s`)* |
| **VmRSS (início → fim)** | `29,756 → 29,856 kB` (**`29.16 MiB`**) | `50,300 → 50,424 kB` (**`49.24 MiB`**) | **`+20,568 kB` (`+20.09 MiB`)** | `27.38 MiB` / `47.45 MiB` |
| **PSS (Proportional Set Size)** | `25,512 kB` (**`24.91 MiB`**) | `45,856 kB` (**`44.78 MiB`**) | `+20,344 kB` (`+19.87 MiB`) | `23.10 MiB` / `43.05 MiB` |
| **RssAnon (heap privado / `.bss`)** | `6,208 kB` (`6.06 MiB`) | `22,728 kB` (`22.20 MiB`) | **`+16,520 kB` (`+16.13 MiB`)** | `5,344 kB` / `21,728 kB` |
| **RssFile (código compartilhado / `.so`)** | `23,288 kB` (`22.74 MiB`) | `27,232 kB` (`26.59 MiB`) | `+3,944 kB` (`+3.85 MiB`) | `22,316 kB` / `26,376 kB` |
| **RssShmem (`softbuffer` Wayland SHM)** | **`360 kB`** (`0.35 MiB`) | **`464 kB`** (`0.45 MiB`) | `+104 kB` (indicador de GPU mais largo) | `376 kB` (`-16 kB`) / `488 kB` (`-24 kB`) |
| **Threads (mín. / máx. / fim)** | **`8 / 8 / 8`** | **`9 / 9 / 9`** | **`+1`** (`cuda0000b00002d`) | `8` / `9` |
| **Descritores de arquivo abertos (mín. / máx. / fim)** | **`55 / 55 / 55`** | **`74 / 74 / 74`** | **`+19`** (`/dev/nvidia*` + DRM) | `55` / `74` |
| **`.so` NVIDIA/CUDA mapeados (`smaps`)** | `0 kB` (`0` mapeamentos) | `5,628 kB` RSS de arquivo (`11` mapeamentos: `libcuda.so.595.104.02`, `libnvidia-ml.so.595.104.02`, `/dev/nvidiactl`) + `~16.1 MiB` `RssAnon` | Custo exato do driver | Idêntico |

### Prova zero-NVML para GPU oculta por espaço (`PID 3884294`)

Para verificar que `pulse_config::TopBarConfig::required_poll_plan_for_fit` exclui `PollMask::GPU_NVML` sempre que um indicador de GPU **ativado** nas posições finais é ocultado por espaço enquanto o painel está fechado, o Pulse foi iniciado do zero com um layout de 5 módulos em fonte `Large` (`CPU | Memória | Rede | Armazenamento | GPU`, no qual `CPU` e `Memória` consomem o teto de `540 px` do painel e o indicador `GPU` ativado fica oculto por falta de espaço):

| Métrica | Resultado medido (`PID 3884294`, estabilizado após 6 ticks fechados) | Veredito |
| :--- | :--- | :---: |
| **Mapeamentos NVIDIA / CUDA / NVML em `/proc/<pid>/smaps`** | **`0` mapeamentos (`0 kB` de tamanho virtual, `0 kB` de RSS)** | **APROVADO — Zero `dlopen` de NVML** |
| **Threads** | **`8`** (nenhuma thread worker `cuda0000b00002d` criada) | **APROVADO** |
| **VmRSS / PSS / RssShmem / FDs abertos** | `28.44 MiB` (`29,124 kB`) / `24.12 MiB` (`24,699 kB`) / `400 kB` / `42` FDs | **APROVADO** |

> **Por que a NVML em D0 ativa adiciona ~20 MiB de RSS:** Mesmo quando o próprio Pulse aloca zero buffers de GPU, a `libnvidia-ml.so.595.104.02` da NVIDIA carrega `libcuda.so.595.104.02`, que mapeia `5.50 MiB` de código compartilhado mais `~16 MiB` de `.bss`/heap privado do driver e cria uma thread de eventos `cuda0000b00002d`. Quando o indicador de GPU está desativado, oculto por falta de espaço no painel, ou quando todas as GPUs NVIDIA estão suspensas em PCI D3cold (`rtd3_sleep_guard = true`), o Pulse pula `Nvml::init()` por completo — zero bibliotecas NVIDIA são mapeadas e a ociosidade fechada permanece em **`8` threads / `28.4–29.2 MiB` de RSS (`24.1–24.9 MiB` de PSS)**.
>
> **Nota honesta de RSS vs. linha de base pré-i18n:** Em comparação com a linha de base pré-i18n (`27.38 MiB` no Caso A / `47.45 MiB` no Caso B), o RSS fechado em partida a frio subiu `~1.8 MiB` (`+0.86 MiB` `RssAnon` + `+0.95 MiB` `RssFile`) devido ao pacote de localização Fluent de 1,276 chaves embutido e ao estado do Orçamento de espaço e cache seletivo, enquanto **a CPU ociosa fechada em 120 s caiu `-23.1%` (Caso A) e `-13.4%` (Caso B)** e o Wayland SHM fechado caiu **`-16` a `-24 kB`**.

---

## 4. Detalhamento completo de threads `/proc/<pid>/task/*/comm`

Verificado via `/proc/<pid>/task/*/comm`, `/proc/<pid>/task/*/wchan`, rastreamento de inicialização `strace -f` `clone3`/`prctl(PR_SET_NAME)` e grafo de dependências do `Cargo.lock`:

| # | `comm` da thread | `wchan` (Ocioso) | Caso A (CPU 120 s) | Caso B (CPU 120 s) | Origem exata e função |
| :-: | :--- | :--- | :---: | :---: | :--- |
| 1 | `cosmic-ext-appl` | `ep_poll` | `0.067%` (`8` ticks) | `0.075%` (`9` ticks) | Loop principal de UI e eventos Wayland `winit`/`iced`/`tiny-skia` |
| 2 | `tokio-rt-worker` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Única thread worker do runtime Tokio (`TOKIO_WORKER_THREADS=1`); executa o observador `cosmic-config` e `zbus 6.6.0` sob demanda da camada Cold |
| 3 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Thread de protocolo Wayland `cosmic_panel_applet` do `libcosmic` / `sctk` `calloop` (verificada no `strace` recebendo eventos de registro `cosmic_panel_applet`) |
| 4 | `smithay-clipboa` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Thread de data-device Wayland do `smithay-clipboard 0.8.0` criada por `iced_winit` / `window_clipboard` |
| 5 | `pulse-poller` | `futex_do_wait` | `0.017%` (`2` ticks) | `0.042%` (`5` ticks) | Única thread de SO dedicada de telemetria do Pulse (`mpsc::recv_timeout` dormindo de forma limpa entre coletas; zero threads de temporizador extras) |
| 6 | `cosmic-ext-appl` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Thread adaptadora AT-SPI2 upstream de `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`) monitorando `org.a11y.Status.ScreenReaderEnabled` |
| 7 | `blocking-1` | `futex_do_wait` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Thread de pool `blocking` do `zbus 5.19.0` upstream criada estritamente pela #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 8 | `async-io` | `ep_poll` | `0.000%` (`0` ticks) | `0.000%` (`0` ticks) | Thread reatora `async-io` do `zbus 5.19.0` upstream criada estritamente pela #6 (`accesskit_unix@6c20249` → `atspi` → `zbus 5`) |
| 9 | `cuda0000b00002d` | `poll_schedule_timeout` | *(ausente)* | `0.000%` (`0` ticks) | **Apenas NVIDIA em D0 ativa:** thread interna de eventos do driver `libcuda.so.595.104.02` para o barramento PCI `0000:02` |
| 10 | `tokio-rt-worker` *(transitória, apenas com painel flutuante aberto)* | `ep_poll` | *(ausente)* | *(ausente)* | **Apenas com painel flutuante aberto:** thread manipuladora Wayland de `activation_token_subscription` do `libcosmic` (herda o `comm` `tokio-rt-worker` via `std::thread::spawn` a partir do Tokio); encerra-se de forma limpa ao definir `token_tx = None` a cada fechamento |

### Verificação de `zbus 6` somente Tokio (`Cargo.lock`)

A inspeção direta do `Cargo.lock` confirma que a pilha D-Bus própria do Pulse possui **zero** dependências de `async-io` ou `blocking`:
- `pulse-telemetry 0.1.0`, `cosmic-ext-applet-pulse 0.1.0`, `cosmic-config 1.0.0`, `libcosmic 1.0.0`, `ashpd 0.14.3` → **`zbus 6.6.0`** (depende APENAS de `zbus_macros` e `zbus_utils`; executa estritamente no único worker Tokio do Pulse).
- `accesskit_unix 0.18.0` (`wash2/accesskit#6c20249`), `atspi-common 0.13.0`, `atspi-proxies 0.13.0` → **`zbus 5.19.0`** (depende de `async-io` + `blocking`). Essa dependência `a11y` upstream do `libcosmic` é a única origem das threads #6–#8.

### Verificação de `OwnedFd` persistentes da camada Hot (Caso A, `55` FDs)

A inspeção de `/proc/3885161/fd` durante o Caso A confirma **zero** FDs persistentes em barramentos `hwmon` lentos (`spd5118`, `nvme`, `acpi_fan`, `iwlwifi`):
- `OwnedFd`s persistentes de `/proc` e `/sys` da camada Hot: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg`, `/proc/swaps`, `/proc/<pid>/net/dev`, `/sys/devices/platform/coretemp.0/hwmon/hwmon13/temp1_input` (`CoretempMode::PackageOnly` — apenas o sensor único de pacote), `/sys/devices/virtual/block/zram0/{mm_stat,disksize,comp_algorithm}` e nós `{operstate,carrier}` por interface de rede.
- FDs de runtime: `10` `eventfd`, `8` `eventpoll`, `4` `socket`, `4` `timerfd` (todos desarmados), `3` `pipe`, `5` SHM/memfd.

---

## 5. Auditoria de syscalls em regime permanente (`strace`)

Como o Pop!_OS vem configurado com `kernel.yama.ptrace_scope = 1`, o comando `strace -f -ttt -T` foi iniciado como pai direto de `cosmic-ext-applet-pulse` dentro do `cosmic-panel` (100% compatível com YAMA sem `sudo`, preservando o FD herdado `WAYLAND_SOCKET`) em execuções dedicadas, separadas das medições de CPU de 120 s sem rastreamento. Os primeiros `15.0 s` de inicialização/aquecimento foram excluídos para isolar a verdadeira atividade em regime permanente com o painel fechado.

### Caso A — Ocioso fechado sem GPU (janela em regime permanente de `62.67 s`: `t = 15.0 s .. 77.67 s`)

- **Total de syscalls:** `3,020` chamadas em `62.67 s` = **`48.19 syscalls/s`** entre todas as 8 threads (vs. `48.45/s` na linha de base pré-endurecimento)
- **`execve` / `execveat` em regime permanente:** **`0`** (zero subprocessos de telemetria em todo o ciclo de vida; os únicos `execve` na inicialização foram consultas upstream de fonte/portal de `winit-wayland`/`sctk-adwaita`: `dbus-send`, `gsettings`, `fc-match`)
- **`timerfd_settime` em regime permanente:** **`0`**
- **`ioctl` NVML em regime permanente:** **`0`** (`0` FDs `/dev/nvidia*` abertos)

| Syscall | Chamadas (`62.67 s`) | Chamadas / s | Função |
| :--- | ---: | ---: | :--- |
| `pread64` | 888 | 14.17 | Leituras de telemetria em `OwnedFd` persistentes da camada Hot |
| `futex` | 724 | 11.55 | Sono `mpsc::recv_timeout(2s)` de `pulse-poller` + sincronizações de mutex |
| `read` | 313 | 4.99 | Acionamentos de eventfd/pipe (drenos não bloqueantes `EAGAIN`) |
| `epoll_ctl` | 251 | 4.01 | Armamento do loop de eventos `calloop` / `winit` |
| `epoll_pwait` | 251 | 4.01 | Esperas ociosas da UI principal + `sctk` + `smithay-clipboard` |
| `write` | 196 | 3.13 | Notificações de despertar via eventfd |
| `epoll_wait` | 140 | 2.23 | Esperas ociosas do worker Tokio + `accesskit_unix` |
| `recvmsg` | 126 | 2.01 | Leituras no socket Wayland |
| `brk` | 60 | 0.96 | Pequenos ajustes de heap glibc (`M_ARENA_MAX=2`) |
| `sendmsg` | 31 | 0.49 | **Commits exatos de quadros Wayland a cada 2.0 s com painel fechado (`31` em `62.67 s`)** |
| `madvise` | 18 | 0.29 | Recuperação de páginas de heap |
| `openat` | 10 | 0.16 | **Leitura da camada Warm em `/sys/class/net/<nic>/speed` uma vez a cada `6.0 s`** |
| `close` | 10 | 0.16 | Fechamento correspondente da verificação de velocidade de NIC da camada Warm |
| `mprotect` | 2 | 0.03 | Atualizações de proteção de páginas do alocador |

### Caso B — Ocioso fechado com NVML em D0 ativa (janela em regime permanente de `32.64 s`: `t = 15.0 s .. 47.64 s`)

- **Total de syscalls:** `1,849` chamadas em `32.64 s` = **`56.64 syscalls/s`** entre todas as 9 threads (`602` `pread64`, `21` `openat`/`close`, `16` `sendmsg` = `0.49 /s`)
- **`execve` em regime permanente:** **`0`** | **`timerfd_settime` em regime permanente:** **`0`**
- **Cadência de `ioctl` NVML (prova da ADR 0003):** **`2` chamadas em `32.64 s` (`0.061 /s`)** — confirmando empiricamente que, após `3` amostras consecutivas de `0%` de uso da GPU, o **recuo ocioso de 15 segundos da ADR 0003** reduz as consultas NVML em D0 ativa de uma a cada `2 s` para uma a cada `15 s`, permitindo que o PCI runtime PM do kernel entre em D3cold sem interferência.

---

## 6. Prova de vazamento em 20 ciclos de abrir/fechar o painel flutuante

### Metodologia

Executada ao vivo em uma instância recém-iniciada do Pulse `5e87307` com configuração padrão (`PID 3886162`, RTX 5090 em D0 ativa habilitada) usando `/dev/uinput` (ponteiro absoluto virtual `python3-evdev` sob ACL padrão de sessão, zero root/`sudo`) enviando cliques Wayland reais através de `cosmic-comp` → `cosmic-panel`, seguida de uma verificação pontual de 5 ciclos de queda instantânea de FDs na versão final `86c0533` (`PID 3917621`):
1. Mover o cursor para uma coordenada neutra e clicar no indicador de CPU do Pulse no painel superior para abrir o painel flutuante Bento em vidro fosco de `440 px`.
2. Verificar programaticamente o estado aberto (`RssShmem > 4,000 kB` e `Threads >= 10`), coletar amostra Aberto (`+1.5 s`) e registrar `/proc/<pid>/{status,smaps_rollup,fd}`.
3. Clicar no botão Fechar (`×`) no cabeçalho do painel flutuante para fechar.
4. Verificar programaticamente o estado fechado (`RssShmem < 1,000 kB` e `Threads == 9`), coletar amostra imediatamente após fechar (`+0.3 s` para `malloc_trim(0)`, encerramento da thread Wayland e queda de FDs) e estabilizado após fechar (`+1.5 s`), registrando `/proc/<pid>/{status,smaps_rollup,fd}`.
5. Repetir por **20 ciclos consecutivos** (`20/20` aberturas verificadas, `20/20` fechamentos verificados) e aguardar `+5.0 s` estabilizado fechado.

### Tabela de prova de vazamento (`PID 3886162`, pós-endurecimento `5e87307`)

| Ponto de verificação | VmRSS | RssAnon | RssShmem | PSS | Threads | FDs abertos (+0.3 s → +1.5 s) | Observações |
| :--- | ---: | ---: | ---: | ---: | :---: | :---: | :--- |
| **Linha de base (0 aberturas, fechado)** | `50,424 kB` (`49.24 MiB`) | `22,728 kB` | `464 kB` | `45,856 kB` | `9` | `74` | Estado fechado a frio antes de abrir o painel flutuante |
| **Ciclo 1 — Aberto** | `64,592 kB` (`63.08 MiB`) | `25,780 kB` | `10,976 kB` | `54,372 kB` | `10` | `114` | `+1` thread de token, `+10.27 MiB` SHM HiDPI 2×, `zbus 6` sob demanda + FDs `AllCores` |
| **Ciclo 1 — Fechado** | `52,300 kB` (`51.07 MiB`) | `23,872 kB` | `464 kB` | `47,210 kB` | `9` | `107 → 83` | `-12,292 kB` recuperados via `malloc_trim(0)` + descarte de SHM; `+9` FDs únicos de `zbus 6` sob demanda / camada Warm |
| **Ciclo 5 — Aberto** | `64,808 kB` (`63.29 MiB`) | `25,868 kB` | `10,976 kB` | `54,462 kB` | `10` | `114` | Idênticos `10` threads, `10,976 kB` SHM, `114` FDs |
| **Ciclo 5 — Fechado** | `52,600 kB` (`51.37 MiB`) | `24,172 kB` | `464 kB` | `47,510 kB` | `9` | `107 → 83` | Delta `0` de threads/SHM/FDs vs. Ciclo 1 |
| **Ciclo 10 — Aberto** | `64,908 kB` (`63.39 MiB`) | `25,968 kB` | `10,976 kB` | `54,562 kB` | `10` | `114` | Idênticos `10` threads, `10,976 kB` SHM, `114` FDs |
| **Ciclo 10 — Fechado** | `52,728 kB` (`51.49 MiB`) | `24,300 kB` | `464 kB` | `47,638 kB` | `9` | `107 → 83` | Platô de RSS em desaceleração (`+128 kB` em 5 ciclos) |
| **Ciclo 15 — Aberto** | `64,928 kB` (`63.41 MiB`) | `25,988 kB` | `10,976 kB` | `54,582 kB` | `10` | `114` | Idênticos `10` threads, `10,976 kB` SHM, `114` FDs |
| **Ciclo 15 — Fechado** | `52,760 kB` (`51.52 MiB`) | `24,332 kB` | `464 kB` | `47,670 kB` | `9` | `107 → 83` | Apenas `+32 kB` nos Ciclos 10–15 |
| **Ciclo 20 — Aberto** | `65,024 kB` (`63.50 MiB`) | `26,084 kB` | `10,976 kB` | `54,677 kB` | `10` | `114` | Idênticos `10` threads, `10,976 kB` SHM, `114` FDs |
| **Ciclo 20 — Fechado** | `52,852 kB` (`51.61 MiB`) | `24,424 kB` | `464 kB` | `47,761 kB` | `9` | `107 → 83` | **`0` vazamento de threads, `0 kB` de vazamento SHM, `0` vazamento de FDs nos 20 ciclos** |
| **Estabilizado pós-20× (+5 s)** | **`52,852 kB` (`51.61 MiB`)** | `24,424 kB` | **`464 kB`** | `47,761 kB` | **`9`** | **`83`** | **20/20 ciclos verificados; `+552 kB` no total do Ciclo 1→20 (`-88 kB` mais enxuto que a linha de base `+640 kB`)** |

### Análise de vazamentos
- **Zero vazamentos de threads (`9 → 10 → 9` em 20/20 ciclos):** Comprova que condicionar `activation_token_subscription` em `PulseApplet::subscription` a `self.nav.popup` junto ao descarte `self.token_tx = None` em `finish_popup_close()` encerra de forma limpa a thread manipuladora de tokens de ativação Wayland do `libcosmic` a cada fechamento.
- **Zero vazamentos de Wayland SHM (`464 → 10,976 → 464 kB` em 20/20 ciclos):** Toda a alocação do buffer `softbuffer` de `10.27 MiB` do painel flutuante é liberada em cada `destroy_popup`.
- **Reconciliação instantânea de FDs após fechar (`114 → 83` imediatamente em `+0.3 s`, verificado em `86c0533`):** Em `5e87307`, os FDs de superfície Wayland caíam imediatamente (`114 → 107` em `+0.3 s`) enquanto o `CpuCollector` fechava seus 24 FDs `coretemp` por núcleo na varredura seguinte (`107 → 83` até `+1.5 s`). Após `86c0533` (`CpuCollector::set_coretemp_mode(PackageOnly)` chamando `close_core_fds()` imediatamente sem esperar a próxima coleta), uma verificação pontual ao vivo de 5 ciclos no `PID 3917621` confirmou **`114 → 83` FDs imediatamente em `+0.3 s` em `5/5` ciclos** (`0` snapshots transitórios de `107`, `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, PID inalterado do `cosmic-panel` `3710690`, `0` erros de log de popup). Alternar para abas não térmicas (GPU, Discos, Memória, Rede, Energia, Configurações) também derruba `114 → 90` FDs instantaneamente.
- **Platô assintótico de RSS via `malloc_trim(0)`:** O RSS fechado cai **`~12.2 MiB`** imediatamente a cada fechamento. O delta residual de `+552 kB` do Ciclo 1 Fechado (`52,300 kB`) ao Ciclo 20 Fechado (`52,852 kB`) desacelera de forma limpa (`+300 kB` nos Ciclos 1–5 → `+128 kB` em 5–10 → `+32 kB` em 10–15 → `+92 kB` em 15–20) conforme os buffers circulares de histórico e os caches de glifos do `cosmic-text` se estabilizam.

---

## 7. Testes de estresse de resiliência

### 7.1 Trocas rápidas de tema do COSMIC
Foram alternadas ao vivo as configurações de tema da área de trabalho (`com.system76.CosmicTheme.{Mode,Dark,Light}`) entre **Claro**, **Escuro**, **Alto contraste (`is_high_contrast = true`)**, **Vidro fosco Desligado/Ligado (`frosted_applets = false/true`, `frosted = Low/High`)** e **Destaque personalizado (`#FF9F1CFF` Âmbar / `#2EC4B6FF` Esmeralda)** no painel ao vivo `PID 3509237` (25 transições rápidas no total em 2 rodadas de verificação, com `0.7–0.8 s` de intervalo):
- **Contagem de falhas / reinícios:** `0` (`same_pid = true` em todas as 25 transições)
- **Estabilidade de threads / FDs / SHM:** Constantes `9` threads, `74` FDs e `488 kB` SHM durante cada troca
- **Envelope de RSS:** `48,916 kB` linha de base → `49,016 kB` pós-restauração (`+100 kB` no total em 25 recargas completas de tema)

### 7.2 Trocas de orientação do painel Horizontal ↔ Vertical
Foi ciclado ao vivo `com.system76.CosmicPanel.Panel/v1/anchor` por `Top → Left → Bottom → Right → Top` por 2 voltas completas (`8` transições, `1.5 s` de permanência em cada) no `PID 3509237`:
- **Contagem de falhas / travamentos de layout:** `0` (`same_pid = true` em todas as 8 transições)
- **Estabilidade de recursos:** Idênticos `48,972 kB` VmRSS, `21,944 kB` RssAnon, `488 kB` RssShmem, `9` threads e `74` FDs em cada orientação horizontal e vertical.

### 7.3 Recuperação de configuração RON corrompida e parcial
1. **Teste de corrupção na partida a frio:** O Pulse foi encerrado e arquivos RON inválidos foram gravados em `~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/v1/`:
   - `top_bar`: truncado no meio da struct (`(items: [Cpu((show_icon: true, label: Some("BROKEN`)
   - `theme`: sintaxe malformada (`{{{ NOT VALID RON ::: @@@ 12345 ]]]`)
   - `closed_poll_ms`: incompatibilidade de tipo (`"not_a_u64_interval"`)
   - `units`: chave parcial **válida** (`(temp: Fahrenheit, size_standard: Si, net: BitsPerSec)`)
   - **Resultado:** O Pulse iniciou a frio sem problemas (`PID 3540951`), recorreu aos padrões `PerformancePro` para as chaves corrompidas enquanto **preservava `units` válida** (verificado visualmente renderizando `°F` e `Kbps` no painel ao vivo) e operou de forma limpa durante verificação de 10 s (`0.10%` CPU, `48,752 kB` RSS, `9` threads, `74` FDs, zero pânicos no `journalctl`).
2. **Teste de corrupção em recarga a quente ao vivo:** Enquanto `PID 3540951` estava em execução, foram gravados `alerts` inválido (`CORRUPT_HOT_WRITE(((`) e `open_poll_ms` com estouro numérico (`42949672959999999999999999`) diretamente em `v1/`.
   - **Resultado:** Zero falha (`same_pid = true`), constantes `9` threads e `74` FDs, `48,884 kB` RSS, zero pânicos no `journalctl`.

### 7.4 Teste de tortura P0 de estouro e congelamento por orientação do painel (`5e87307`)
Com `X-OverflowMinSize=1` instalado e o `cosmic-panel` PID `3710690` ativo, o painel flutuante **Configurações → Barra** do Pulse foi aberto e mantido aberto continuamente durante:
1. Todas as **5 predefinições em um clique** (*Minimalista*, *Desempenho Pro*, *Monitor térmico*, *Barra de energia*, *Apenas microanéis*) clicadas ao vivo em sequência.
2. Um **layout de estresse de 8 módulos em fonte Grande (`Large`)** (`1,511 / 540 px · 6 hidden for space`), confirmando visualmente a ocultação ativa na barra superior (`2/8` indicadores cabendo e renderizados de forma limpa dentro do teto de `540 px`) e os selos âmbar ao vivo `Oculto — sem espaço` nas Configurações.
3. Ciclagem completa ao vivo nas **4 orientações do painel** (`Top → Left → Bottom → Right → Top`) enquanto Configurações permanecia aberto.
4. Verificação de responsividade pós-tortura: o relógio do painel continuou avançando normalmente (`03:48:59 → 03:49:01`) e clicar no Pulse alternou o painel flutuante sem problemas (`4,304 ↔ 14,816 kB` SHM).
- **Resultado: 100% APROVADO.** O PID `3710690` do `cosmic-panel` nunca mudou, `journalctl --user` registrou **`0`** mensagens `No parent surface found for popup` e **`0`** mensagens `surface missing from known popups`, e não ocorreu nenhum travamento ou falha do applet.

---

## 8. Análise de CPU com painel flutuante aberto e `Autosize` do `libcosmic` (`5e87307`)

Medido ao vivo no `PID 3886162` (`440 px` de largura lógica = `880 px` físicos na escala HiDPI de 200%, Vidro fosco ativado, RTX 5090 em D0 ativa, `open_poll_ms = 1000`), mantendo o cursor em posição neutra `(40, 1200)` para eliminar ruído de hover, comparado diretamente à linha de base pré-endurecimento `99d013f`:

| Visualização do painel flutuante | Janela | CPU pós-endurecimento (`5e87307`) | Linha de base pré-endurecimento | Delta | UI principal / `pulse-poller` | VmRSS (`PSS`) | RssShmem | Thr / FDs |
| :--- | :---: | :---: | :---: | :---: | :---: | ---: | ---: | :---: |
| **Resumo (ao vivo 1 Hz)** | `15.0 s` | **`2.53%`** | `2.87%` | **`-11.8%`** | `2.07%` / `0.40%` | `63.58 MiB` (`53.47`) | `10,976 kB` | `10 / 114` |
| **Resumo (pausado 0 Hz)** | `12.0 s` | **`1.00%`** | `0.58%` | `+0.42%` | **`0.25%`** / `0.67%` | `63.50 MiB` (`53.40`) | `10,976 kB` | `10 / 114` |
| **Aba CPU (1 Hz)** | `12.0 s` | **`3.00%`** | `2.58%` | `+16.3%` | `2.00%` / `0.92%` | `64.49 MiB` (`54.38`) | `10,976 kB` | `10 / 114` |
| **Aba GPU (1 Hz)** | `12.0 s` | **`1.08%`** | `1.58%` | **`-31.6%`** | `0.67%` / `0.42%` | `64.48 MiB` (`54.37`) | `10,976 kB` | **`10 / 90`** |
| **Aba Sensores / Ventoinhas (1 Hz)** | `12.0 s` | **`2.33%`** | `2.50%` | **`-6.8%`** | `1.83%` / `0.42%` | `65.82 MiB` (`55.72`) | `10,976 kB` | `10 / 114` |
| **Aba Discos / Armazenamento (1 Hz)** | `12.0 s` | **`0.67%`** | `1.25%` | **`-46.4%`** | `0.58%` / `0.08%` | `65.04 MiB` (`54.94`) | `10,976 kB` | **`10 / 90`** |
| **Aba Memória (1 Hz)** | `12.0 s` | **`1.67%`** | `1.92%` | **`-13.0%`** | `0.83%` / `0.83%` | `64.98 MiB` (`54.87`) | `10,976 kB` | **`10 / 90`** |
| **Aba Rede (1 Hz)** | `12.0 s` | **`2.17%`** | `2.08%` | `+4.3%` | `2.08%` / `0.08%` | `65.27 MiB` (`55.17`) | `10,976 kB` | **`10 / 90`** |
| **Aba Energia (1 Hz)** | `12.0 s` | **`0.58%`** | `0.83%` | **`-30.1%`** | `0.67%` / `0.17%` | `65.10 MiB` (`55.00`) | `10,976 kB` | **`10 / 90`** |
| **Estúdio de Configurações** | `10.0 s` | **`0.60%`** | `0.60%` | **`0.0%`** | `0.50%` / `0.20%` | `66.73 MiB` (`56.29`) | `10,976 kB` | **`10 / 90`** |
| **Fechado pós-abas (+3 s)** | — | — | — | — | — | **`54.26 MiB` (`48.96`)** | **`464 kB`** | **`9 / 83`** |

### Análise honesta da CPU com painel flutuante aberto e do `Autosize` do `libcosmic`
1. **Ganhos expressivos do cache seletivo nas abas detalhadas e no Resumo:** Substituir `clear_all()` cego em cada tick de 1 Hz por invalidação quantizada por aba ativa em `TabChartCaches`, restringir `OverviewChartCaches` a `TabId::Overview`, agrupar preenchimentos da grade por núcleo e colapsar trechos planos de minigráficos reduziu a CPU ao vivo em **`-46.4%` em Discos (`1.25% → 0.67%`)**, **`-31.6%` em GPU (`1.58% → 1.08%`)**, **`-30.1%` em Energia (`0.83% → 0.58%`)**, **`-13.0%` em Memória (`1.92% → 1.67%`)**, **`-11.8%` no Resumo (`2.87% → 2.53%`, `-22.5%` na thread de UI)** e **`-6.8%` em Sensores (`2.50% → 2.33%`)**, mantendo o **Estúdio de Configurações completamente estável em `0.60%`** mesmo após adicionar o visualizador ao vivo de Espaço do painel.
2. **Zero loop descontrolado de redesenho do `Autosize` quando ocioso:** Em `libcosmic@3479b2fd`, `popup_container()` envolve o painel flutuante em `Autosize` (`src/widget/autosize.rs`), e `iced/winit/src/lib.rs:1423–1467` injeta `Event::Wayland(RequestResize)` em cada passagem ativa de atualização de janela, comparando `requested_size.cast::<u32>()` às dimensões físicas da superfície. Pausar a telemetria ao vivo no Resumo derruba a thread principal de UI de `2.07%` para **`0.25%`** (3 ticks em `12.0 s`), confirmando que o layout fixo de `440 px` do Pulse (`POPUP_TARGET_WIDTH`) nunca dispara um ciclo de realimentação de configure/resize.
3. **De onde vem o restante dos `~2.1%` de custo da UI ao vivo no Resumo:** Como o Pulse desativa deliberadamente `wgpu` para evitar `~150–300 MiB` de RSS de contexto GPU Vulkan/Mesa dentro de um applet de painel, cada atualização de telemetria a `1 Hz` rasteriza o painel Bento translúcido em vidro fosco de `440×~750` lógicos (`880×~1500` físicos a 200% HiDPI) na CPU via `iced_tiny_skia`, executa uma passagem de layout `Autosize` e copia para o buffer SHM `softbuffer`. Como o `libcosmic` mantém o painel flutuante ativo apenas enquanto o usuário o inspeciona ativamente, o impacto total no desktop retorna para **`0.083%–0.108%`** no instante em que o painel flutuante é fechado.
4. **O controle de recursos por aba ativa funciona de ponta a ponta:** Alternar de Resumo/CPU/Sensores (`114` FDs) para GPU, Discos, Memória, Rede, Energia ou Configurações libera imediatamente todos os 24 FDs `coretemp` `AllCores` (`114 → 90` FDs), e `pulse-poller` cai para `0.08%` nas abas que não varrem `/proc/[pid]/stat` (`TOP_PROCS`).

---

## 9. Internacionalização em 11 idiomas e impacto de `DeviceCapabilities` no release

Após a linha de base de 1 idioma (`86c0533`), o Pulse concluiu dois marcos finais da v0.1.0 com **zero alterações de dependências no `Cargo.lock`** (`cargo-sources.json` do Flatpak inalterado):

1. **Localização da Onda 1 em 11 idiomas (`cf39170` / `176def4`):** Adicionados 10 catálogos Fluent LTR completos (`de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; marco histórico de `14,036` chaves embarcadas no total / `1,276` por idioma), metadados `.desktop` localizados e refinamentos visuais ao vivo em 440 px.
2. **Endurecimento multi-dispositivo `DeviceCapabilities` e AppStream Metainfo em 11 idiomas (`5505ec6`..`1e0aec7`):** Adicionada modelagem `DeviceCapabilities` sem syscalls, orçamento de barra superior sensível à visibilidade (`fit_top_bar_to_budget_with_visibility`), endurecimento de coletores Zswap/bateria dupla/DRM/ARM64, renomeação da aba para `Sensores`, estados adaptativos `Economia` (`Power Saver`) e `Vídeo por software` (`Software Display`), `metainfo.xml` em 11 idiomas e `+23` chaves Fluent líquidas por idioma (**`14,289` chaves validadas no total; `1,299` por idioma**).

### Evolução da pegada do binário de release e do `.deb`

| Métrica | Linha de base 1 idioma (`86c0533`) | Onda 1 — 11 idiomas (`1,276` chaves/idioma) | Final v0.1.0 (`1,299` chaves/idioma, `1e0aec7`) | Delta vs. linha de base 1 idioma |
| :--- | :---: | :---: | :---: | :---: |
| **Binário stripped (`target/release/cosmic-ext-applet-pulse`)** | `21,491,552` B (`20.50 MiB`) | `22,297,312` B (`21.26 MiB`) | **`22,417,632` B (`21.38 MiB`)** | **`+926,080` B (`+904.38 KiB`, `+4.31%`)** |
| **ELF `text` (`size`, incl. `.rodata`)** | `20,931,097` B | `21,735,449` B | **`21,855,313` B** | `+924,216` B (`+4.42%`) |
| **ELF `readelf -SW` `.text` / `.rodata`** | — | `.text = 15,948,121` B / `.rodata = 3,843,532` B | **`.text = 16,048,841` B (`0xf4e2c9`) / `.rodata = 3,856,540` B (`0x3ad89c`)** | Catálogos FTL embarcados ficam em `.rodata` |
| **ELF `data` / `bss` (`size`)** | `556,472` B / `11,476` B | `557,800` B / `8,596` B | **`558,216` B / `11,188` B** | `+1,744` B / `-288` B |
| **SHA-256 do binário** | `2a90f97f...b7a6ecc3` | — | `cdcfe9491770194c32a13a5fd18f5b7779144844e8f7592f33057faafae1439a` | Verificado (`just build-release`) |
| **`.deb` nativo (`cosmic-ext-applet-pulse_0.1.0-1_amd64.deb`)** | `6,370,004` B (`6.07 MiB`) | `6,489,756` B (`6.19 MiB`) | **`6,537,296` B (`6.23 MiB`)** | **`+167,292` B (`+163.37 KiB`, `+2.63%`)** |
| **Bibliotecas dinâmicas compartilhadas (`ldd`)** | `libxkbcommon.so.0`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` | Idêntico | **Idêntico (`Depends: libc6 (>= 2.43), libxkbcommon0 (>= 0.5.0)`)** | Zero novas deps |

> **Custo incremental pós-`DeviceCapabilities`:** Comparado à compilação de 11 idiomas da Onda 1 (`22,297,312` B de binário / `6,489,756` B `.deb`), o motor multi-dispositivo `DeviceCapabilities`, os coletores endurecidos, os estados adaptativos de UI, `+253` chaves Fluent nos 11 idiomas (`14,036 → 14,289`) e o AppStream `metainfo.xml` em 11 idiomas adicionaram apenas **`+120,320` B (`+117.50 KiB`, `+0.54%`)** ao binário de release stripped e **`+47,540` B (`+46.43 KiB`, `+0.73%`)** ao pacote `.deb` compactado.

### Verificação pontual ao vivo ocioso fechado em idioma não inglês (`de_DE.UTF-8`, partida a frio, 25 s estritamente fechado)

Medido ao vivo no mesmo Bonobo WS dentro do `cosmic-panel` (`PID 1881378`, `LANGUAGE=LANG=de_DE.UTF-8`, configuração padrão `PerformancePro` com RTX 5090 em D0 ativa, `25 s` estritamente fechado):

| Métrica | Ao vivo `de_DE.UTF-8` (`PID 1881378`) | Linha de base 1 idioma D0 ativa (Caso B) | Delta |
| :--- | :---: | :---: | :---: |
| **Estado da GPU** | RTX 5090 D0 ativa (`0000:02:00.0`, `active`/`on`, 11 mapas) | RTX 5090 D0 ativa (11 mapas) | Idêntico |
| **VmRSS** | **`52,292 kB` (`51.07 MiB`)** | `50,424 kB` (`49.24 MiB`) | `+1,868 kB` (`+1.82 MiB`) |
| **PSS** | **`47,805 kB` (`46.68 MiB`)** | `45,856 kB` (`44.78 MiB`) | `+1,949 kB` (`+1.90 MiB`) |
| **RssAnon** | **`23,572 kB` (`23.02 MiB`)** | `22,728 kB` (`22.20 MiB`) | **`+844 kB` (`+0.82 MiB`)** |
| **RssFile** | `28,256 kB` (`27.59 MiB`) | `27,232 kB` (`26.59 MiB`) | `+1,024 kB` (`+1.00 MiB`) |
| **RssShmem** | **`464 kB` (`0.45 MiB`)** | `464 kB` (`0.45 MiB`) | **`0 kB`** |
| **Threads / FDs abertos** | **`9` threads / `74` FDs** | `9` threads / `74` FDs | **`0` / `0`** |

> **Confirmação de heap para idioma único:** O modesto delta de **`+844 kB`** em `RssAnon` confirma que o `LANGUAGE_LOADER` analisa no heap apenas o pacote Fluent ativo não inglês mais o fallback em inglês — nunca todos os 11 catálogos embarcados. Auditorias visuais ao vivo em `de`, `ru`, `zh-Hans` e `ja` dentro do `cosmic-panel` (PID inalterado do painel `3710690`, `0` erros de log de popup, 12/12 visualizações verificadas após `cf39170` e `176def4`) confirmaram zero cortes ou quebras de linha indesejadas em 440 px.

---

## 10. Comandos de auditoria reproduzíveis

```bash
# 1. Build stripped fat-LTO release binary and inspect size / dynamic links
cargo build --release -p cosmic-ext-applet-pulse
ls -lh target/release/cosmic-ext-applet-pulse
size target/release/cosmic-ext-applet-pulse
file target/release/cosmic-ext-applet-pulse
ldd target/release/cosmic-ext-applet-pulse

# 2. Verify live PID, memory breakdown, thread roster, and open FDs in cosmic-panel
PID=$(pidof -s cosmic-ext-applet-pulse)
grep -E 'VmRSS|RssAnon|RssFile|RssShmem|Threads' /proc/$PID/status
grep -E '^(Rss|Pss):' /proc/$PID/smaps_rollup
for t in /proc/$PID/task/*; do echo "$(basename "$t") $(cat "$t/comm") $(cat "$t/wchan")"; done
ls -1 /proc/$PID/fd | wc -l

# 3. Compute exact 120-second idle CPU % from /proc/<pid>/stat (utime + stime)
HZ=$(getconf CLK_TCK)
T0=$(awk '{print $14+$15}' /proc/$PID/stat)
sleep 120
T1=$(awk '{print $14+$15}' /proc/$PID/stat)
awk -v d=$((T1-T0)) -v hz="$HZ" 'BEGIN { printf "120s CPU (1 core): %.4f%% (%d ticks)\n", (d/hz)/120*100, d }'

# 4. Verify zero zbus 6 async-io/blocking deps in Cargo.lock
cargo tree -e features -i zbus

# 5. Steady-state strace (YAMA ptrace_scope=1 compliant without sudo: trace as parent wrapper)
# Place a temporary wrapper at ~/.local/bin/cosmic-ext-applet-pulse executing:
#   exec strace -f -ttt -T -o /tmp/pulse-strace.log -- /path/to/target/release/cosmic-ext-applet-pulse "$@"
# Run for 75s in cosmic-panel, restore the real ELF binary, then verify zero steady-state
# execve and timerfd_settime calls after the first 15s startup window.
```
