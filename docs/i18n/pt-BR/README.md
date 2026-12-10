<div align="center">

<img src="../../../data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg" width="96" height="96" alt="Ícone do Pulse" />

# Pulse

**Monitor de telemetria de hardware e sensores para o desktop COSMIC™**

*Indicadores sem oscilação na barra superior · Resumo Bento em vidro fosco de 440 px · 7 abas de diagnóstico · NVML seguro para RTD3 · Estritamente somente leitura*

[![Versão](https://img.shields.io/github/v/release/FernandoX7/cosmic-ext-applet-pulse?include_prereleases&label=version&color=48b9c7)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases)
[![CI](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml/badge.svg)](https://github.com/FernandoX7/cosmic-ext-applet-pulse/actions/workflows/ci.yml)
[![Licença: GPL-3.0-only / MPL-2.0](https://img.shields.io/badge/license-GPL--3.0--only%20%2F%20MPL--2.0-3b82f6)](../../../NOTICE)
[![Alvo: Pop!_OS COSMIC™ 26.04+](https://img.shields.io/badge/COSMIC%E2%84%A2-Pop!__OS%2026.04%2B-48b9c7)](https://system76.com/cosmic)
<br />
[![Rust 2024 · libcosmic](https://img.shields.io/badge/Rust-2024%20%C2%B7%20libcosmic-dea584)](../../../Cargo.toml)
[![11 idiomas · 14.289 chaves](https://img.shields.io/badge/locales-11%20Languages%20%C2%B7%2014%2C289%20Keys-7c3aed)](#idiomas-suportados)
[![Zero wgpu · Estritamente somente leitura](https://img.shields.io/badge/Zero%20wgpu-Strictly%20Read--Only-16a34a)](#garantia-estritamente-somente-leitura-e-de-privilégio-mínimo)
[![Ocioso 0,083% CPU · 29,2 MiB RSS](https://img.shields.io/badge/Idle-0.083%25%20CPU%20%C2%B7%2029.2%20MiB%20RSS-0d9488)](./PERFORMANCE.md)

<br />

[English](../../../README.md) | [Deutsch](../de/README.md) | [Español](../es/README.md) | [Français](../fr/README.md) | [Italiano](../it/README.md) | [日本語](../ja/README.md) | [한국어](../ko/README.md) | [Polski](../pl/README.md) | **Português (Brasil)** | [Русский](../ru/README.md) | [简体中文](../zh-Hans/README.md)

[Galeria](#galeria-visual) · [Por que o Pulse?](#por-que-o-pulse) · [Arquitetura](#arquitetura) · [Desempenho](#orçamento-de-desempenho-verificado-ao-vivo) · [Instalação](#instalação-e-início-rápido) · [Contribuição](#contribuição-e-desenvolvimento)

</div>

---

O **Pulse** (`cosmic-ext-applet-pulse`, App ID `io.github.fernandox7.CosmicExtAppletPulse`) é um applet de painel original (*clean-room*), estritamente somente leitura, de monitoramento de telemetria de hardware e sensores, desenvolvido nativamente em Rust para o **Pop!_OS COSMIC™ 26.04+** usando `libcosmic` e `cosmic-config`.

Ele combina uma **barra superior personalizável sem oscilação**, um **Resumo Bento em vidro fosco de 440 px**, **7 abas de diagnóstico aprofundado**, um **Estúdio de Configurações e Cores integrado** e um **motor de telemetria Linux de 3 camadas sensível ao barramento** — projetado desde a base para permanecer extremamente leve quando fechado (`0.083%` de CPU ociosa, `29.16 MiB` de RSS, `8` threads), sem jamais inicializar `wgpu`, iniciar subprocessos de telemetria ou acordar uma GPU dedicada suspensa em D3cold.

---

## Galeria visual

<table>
  <tr>
    <th width="50%">Tema escuro — Resumo Bento em vidro fosco</th>
    <th width="50%">Tema claro — Adaptação nativa ao COSMIC™</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-overview.png" alt="Resumo Bento em vidro fosco do Pulse no tema escuro do COSMIC" />
      <br />
      <sub>Indicadores ao vivo sem oscilação na barra superior, matriz de CPU por núcleo com 24 núcleos, cartão multi-GPU, medidores duplos de RPM de ventoinhas, temperaturas DDR5/NVMe, gráfico de rosca segmentado de RAM com taxa ZRAM e resumo de armazenamento SMART.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-light-overview.png" alt="Resumo Bento em vidro fosco do Pulse no tema claro do COSMIC" />
      <br />
      <sub>Acompanha em tempo real os temas claro, escuro, alto contraste, cor de destaque e configurações de desfoque de vidro fosco do compositor COSMIC via superfícies nativas <code>app_popup</code>.</sub>
    </td>
  </tr>
  <tr>
    <th>Diagnósticos Multi-GPU e proteção RTD3 D3cold</th>
    <th>Análise aprofundada de Sensores e Ventoinhas</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-gpu-tab.png" alt="Aba de diagnóstico Multi-GPU do Pulse" />
      <br />
      <sub>Seletor instantâneo entre NVIDIA NVML e Intel/AMD DRM com detalhamento de VRAM, consumo/limite de potência, clocks, PCIe TX/RX desacoplado e proteção de suspensão PCI D3cold sem despertar a GPU.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-sensors-tab.png" alt="Aba de diagnóstico de Sensores e Ventoinhas do Pulse" />
      <br />
      <sub>Medidores semicirculares de RPM de ventoinhas com botões de <strong>Fixar na barra superior</strong> em um clique e árvore completa agrupada do <code>hwmon</code> Linux cobrindo ventoinhas, núcleos de CPU, módulos DIMM DDR5, unidades NVMe e Wi-Fi.</sub>
    </td>
  </tr>
  <tr>
    <th>Estúdio de espaço da barra superior</th>
    <th>Estúdio de cores RGBA / HSVA de 3 camadas e WCAG 2.1</th>
  </tr>
  <tr>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-settings.png" alt="Estúdio de espaço da barra superior do Pulse" />
      <br />
      <sub>Prévia ao vivo inerte da barra superior, medidor de orçamento em pixels em tempo real (<code>483 / 540 px · Cabe</code>), 5 predefinições de um clique sensíveis à orientação e compositor de módulos por prioridade com ocultação automática por falta de espaço.</sub>
    </td>
    <td align="center">
      <img src="../../../data/screenshots/pulse-dark-color-studio.png" alt="Estúdio de cores RGBA de 3 camadas e WCAG 2.1 do Pulse" />
      <br />
      <sub>Controles deslizantes HSVA/RGBA nativos no painel flutuante, editor hexadecimal <code>#RRGGBB</code>/<code>#RRGGBBAA</code>, selo de contraste WCAG 2.1 ao vivo (<code>AAA 7.1:1</code>), amostras selecionadas e pacotes de tema compartilháveis em RON/JSON.</sub>
    </td>
  </tr>
</table>

---

## Por que o Pulse?

### Barra superior personalizável sem oscilação e orçamento de espaço
- **Painéis horizontais e verticais nativos:** Dimensiona ícones e espaçamento dinamicamente via `suggested_size(bool)` e `suggested_padding(bool)` em painéis e docks do COSMIC nas posições Superior, Inferior, Esquerda e Direita.
- **Espaços determinísticos de largura fixa:** `estimate_slot_width_px` reserva larguras horizontais estáveis para que métricas ao vivo nunca façam applets vizinhos tremerem, enquanto o filtro de alterações `PanelRenderKey` pula redesenhos Wayland sempre que texto e minigráficos exibidos permanecem inalterados.
- **Proteção contra estouro encolhível:** Declara `X-OverflowMinSize=1` e calcula um `TopBarFitPlan` ordenado por prioridade (`fit_top_bar_to_budget_with_visibility`), ocultando indicadores excedentes de forma elegante quando o espaço do painel diminui — e podando seus coletores para que um indicador de GPU oculto por espaço mapeie **`0 kB`** de NVML.

### Resumo Bento em vidro fosco de 440 px e adaptação entre dispositivos
- **Vidro fosco autêntico do COSMIC:** Abre exclusivamente por meio de `Action::Surface(app_popup / destroy_popup)` para obter desfoque genuíno do compositor Wayland e recorte de cantos `radius_m`, padronizado em `440 px` de largura para que a grade Bento de 2 colunas e o Estúdio de cores nunca sofram cortes.
- **Adaptação ao hardware real (`DeviceCapabilities`):** Deriva automaticamente as capacidades de hardware a partir das capturas ao vivo com zero syscalls extras — adaptando-se de forma limpa a workstations multi-GPU, notebooks híbridos, desktops sem ventoinhas, placas ARM64 e máquinas virtuais (tratando adequadamente `Zswap`, perfis `Economia de energia` (`Power Saver`), `Vídeo por software` (`Software Display`), agrupamento em 64 barras para CPUs com `>64` núcleos, medidores compactos de 5 dígitos de RPM de ventoinhas e indicadores de hardware ausente consumindo `0 px`).

### Multi-GPU segura para RTD3 e telemetria sem subprocessos
- **Nunca acorda dGPUs suspensas:** Verifica `/sys/bus/pci/devices/<bdf>/power/runtime_status` *antes* de `Nvml::init()` e antes de cada consulta, reduz a frequência de consulta das GPUs ociosas (`0%`) para o recuo de 15 segundos da ADR 0003 após 3 amostras ociosas, filtra picos de consumo pós-despertar e usa encerramento seguro em D3cold (`mem::forget`) para que o Pulse nunca acorde uma GPU NVIDIA suspensa durante a coleta ou ao sair.
- **Zero subprocessos de telemetria:** Lê `/proc`, `/sys`, `libnvidia-ml.so.1` protegido por RTD3 e D-Bus via `zbus 6` somente Tokio diretamente em Rust seguro para memória — zero `nvidia-smi`, `sensors`, `smartctl`, `lscpu`, `ps` ou forks de shell.

### Alertas sem permissões extras, ciência de sandbox e 11 idiomas
- **Notificações por limite com prioridade ao Portal:** Avalia regras integradas de CPU (uso e temperatura), GPU (uso e temperatura), RAM, Swap, capacidade de disco e bateria fraca — além de limites personalizados de sensores `hwmon` (temperaturas/ventoinhas) — com zonas mortas de histerese e intervalo entre notificações, entregando alertas via `org.freedesktop.portal.Notification` sem permissões extras (com fallback nativo para `org.freedesktop.Notifications`).
- **Integração cuidadosa com Flatpak:** Armazena em cache o estado do sandbox uma única vez via `OnceLock`, exibe avisos limpos em vidro fosco nas visualizações restritas pelo sandbox (PIDs / montagens do host) e abre o `cosmic-monitor` (ou um `system_monitor_command` personalizado, via `flatpak-spawn --host` no Flatpak) com tokens de ativação Wayland XDG e coleta de processos sem zumbis via `pidfd_open` + `AsyncFd`.

> [!TIP]
> Clique em qualquer cartão de resumo na grade Bento do **Resumo** para ir diretamente à aba de diagnóstico detalhada correspondente — ou configure o comportamento do clique e a visibilidade por indicador diretamente em **Configurações → Barra**.

<details>
<summary><strong>Explore todas as 7 abas de diagnóstico aprofundado</strong></summary>

1. **CPU:** Minigráfico de área alternável entre `60s` / `5m`, detalhamento de uso Usuário/Sistema/Espera E/S, matriz de barras por núcleo (agrupando workstations com `>64` núcleos de forma limpa em 64 barras) com fallbacks térmicos para `coretemp` esparso/híbrido e plataformas ARM64, governador/EPP/frequências do `cpufreq`, carga média e os 5 processos com mais uso de CPU.
2. **GPU:** Seletor multi-GPU (NVIDIA NVML + Intel/AMD DRM), selo RTD3 `Suspensa (D3)`, detecção de `Vídeo por software` (`simpledrm`, `virtio_gpu`, `vmwgfx`), clocks, consumo/limite de potência, VRAM/GTT, temperaturas de ponto quente e memória, taxa de transferência `PCIe` TX/RX desacoplada e uso opcional de motores DRM via `/proc/<pid>/fdinfo` do mesmo UID.
3. **Sensores:** Faixa rápida de ventoinhas no topo com medidores semicirculares de RPM (incluindo telemetria de RPM alvo/falha), leituras de ciclo PWM, botões **Fixar na barra superior** em um clique e árvore completa agrupada de chips `hwmon` do Linux (`coretemp`, `acpi_fan`, módulos DIMM DDR5 `spd5118`, `nvme`, `iwlwifi`, `acpitz`, USB-C `ucsi`, `hwmon` de GPU).
4. **Discos (Armazenamento):** Minigráficos de série dupla Leitura/Gravação por dispositivo, correlação de disco subjacente `dm_name` para LUKS/LVM/RAID, diagnósticos de saúde SMART NVMe/ATA via `UDisks2` (`TtlCache` de `60 s` com atualização manual em um clique) e barras de capacidade de sistemas de arquivos locais (excluindo ruído de montagens remotas e binds do Flatpak).
5. **Memória:** Gráfico de rosca segmentado de RAM Usada/Cache/Livre, histórico de `60s` / `5m`, taxa de compressão e economia de `ZRAM`, telemetria Linux `Zswap`/`Zswapped`, dispositivos de Swap em disco e os 5 processos com mais uso de memória.
6. **Rede:** Resumo agregado físico RX/TX, filtros de interfaces Virtuais/Contêiner e VPN/Tailscale, minigráficos de série dupla por interface, totais de bytes da sessão e desde a inicialização, contadores de erros/descartes e metadados condicionais do `NetworkManager` com SSID Wi-Fi, intensidade do sinal e taxa de bits negociada.
7. **Energia:** Status da alimentação CA, potência de carga/descarga de bateria simples ou dupla, tempo restante, saúde e contagem de ciclos da bateria (com precisão em Wh usando `voltage_min_design` nominal), limites de carga somente leitura, leitura do consumo da GPU e perfil ao vivo do `system76-power` / `UPower.PowerProfiles` (`Desempenho`, `Equilibrado`, `Economia de energia`) e modo gráfico alternável.

</details>

<details>
<summary><strong>Explore as 5 predefinições de layout da barra superior em um clique</strong></summary>

Cada predefinição é ajustada para caber confortavelmente dentro do limite padrão de `<= 500 px` por seção lateral do painel do COSMIC:

| Predefinição | Largura padrão | Módulos incluídos | Ideal para |
| :--- | :---: | :--- | :--- |
| **Minimalista** | `123 px` | CPU % · Memória % *(Sem borda)* | Painéis ultracompactos e docks estreitos |
| **Desempenho Pro** *(Padrão)* | `483 px` | Minigráfico CPU + % + temp. pacote °C · GPU % + °C · Barra Memória + % · Rede ↓/↑ | Workstations, jogos e uso diário |
| **Monitor térmico** | `427 px` | CPU % + temp. pacote °C · GPU °C + W · RPM máx. ventoinha · Armazenamento L/E *(Individual)* | Resfriamento, térmicas e E/S de disco |
| **Barra de energia** | `498 px` | CPU % + °C · GPU %/D3 · Memória % · Armazenamento L/E · Rede ↓/↑ · Bateria % + W *(Compacto)* | Notebooks e workstations com telemetria completa |
| **Apenas microanéis** | `146 px` | Anéis radiais para CPU · GPU · Memória · Bateria *(Bateria oculta automaticamente em desktops)* | Barras superiores de alta densidade em estilo ícone |

</details>

<details>
<summary><strong>Explore o Estúdio de cores de 3 camadas e todas as 13 paletas selecionadas</strong></summary>

Abra **Configurações → Cores** para personalizar cada camada visual diretamente dentro do painel flutuante de 440 px:

- **Camada 1 — 13 paletas selecionadas:** *Nativo do sistema (destaque ao vivo)*, *Verde-azulado e âmbar*, *Catppuccin Mocha*, *Catppuccin Latte*, *Nord Frost*, *Tokyo Night*, *Dracula*, *Gruvbox*, *Rosé Pine*, *Solarized*, *Mapa de calor térmico*, *Monocromático* e *Neon cyberpunk*.
- **Camada 2 — Sobreposições por módulo e por elemento:** Ajuste fino independente de 9 elementos de cor e opacidade de preenchimento (globalmente ou por módulo) em todos os 8 domínios `ModuleId` (**CPU**, **GPU**, **Memória**, **Térmico**, **Ventoinha**, **Armazenamento**, **Rede**, **Bateria**).
- **Camada 3 — Estúdio RGBA / HSVA / HEX e guarda WCAG 2.1:** Ajuste controles deslizantes de Matiz/Saturação/Brilho/Alfa, cole códigos hexadecimais `#RRGGBB` / `#RRGGBBAA`, alterne entre modo Sólido e rampas de limite Normal→Aviso→Crítico, ative a guarda automática de contraste **WCAG 2.1 AA / AAA** e exporte/importe pacotes de tema validados em **RON** ou **JSON** (limitados a `64 KiB`).

</details>

---

## Arquitetura

O Pulse impõe limites rígidos de crate em tempo de compilação para que coletores de hardware e modelos de configuração permaneçam totalmente headless, testáveis e isolados de toolkits gráficos:

```mermaid
flowchart LR
    subgraph T["crates/pulse-telemetry (MPL-2.0 · Zero GUI / wgpu)"]
        HOT["Hot Tier<br/>OwnedFd + pread64<br/>/proc · coretemp · RTD3 NVML"]
        WARM["Warm Tier<br/>Open-on-Demand<br/>hwmon · cpufreq · PCIe · fdinfo"]
        COLD["Cold / Push Tier<br/>Tokio-Only zbus 6<br/>SMART 60s · Power · Wi-Fi"]
        ENG["TelemetryEngine<br/>PollMask · 60s/300s Rings"]
        HOT & WARM & COLD --> ENG
    end

    subgraph C["crates/pulse-config (MPL-2.0 · Zero GUI)"]
        CFG["PulseConfig v1 (RON)<br/>DeviceCapabilities<br/>TopBarFitPlan · PollPlan<br/>3-Tier RGBA / WCAG 2.1"]
    end

    subgraph A["crates/cosmic-ext-applet-pulse (GPL-3.0-only · Zero wgpu)"]
        POLLER["pulse-poller Thread<br/>mpsc::recv_timeout<br/>XDG Portal Alerts"]
        UI["PanelRenderKey Gate<br/>libcosmic tiny-skia UI<br/>Top Bar · 440 px Bento<br/>7 Tabs · Settings · pidfd"]
        POLLER --> UI
    end

    ENG -->|"SystemSnapshot"| CFG
    ENG -->|"Sweeps"| POLLER
    CFG -->|"PollPlan"| POLLER
    CFG -->|"Theme & Fit"| UI
```

> [!NOTE]
> **Por que zero `wgpu`?** Ativar `wgpu` com Vulkan/Mesa em um applet de painel Wayland de longa duração normalmente adiciona `~150–300 MiB` de RSS residente de driver/contexto e acorda GPUs dedicadas. O Pulse renderiza com nitidez via rasterização por software `iced_tiny_skia`, mantendo a memória com painel fechado abaixo de `30 MiB` de RSS (`24.9 MiB` de PSS) e liberando integralmente o buffer SHM de `10.27 MiB` do painel flutuante HiDPI imediatamente a cada fechamento.

---

## Orçamento de desempenho verificado ao vivo

Todas as medições abaixo foram registradas ao vivo no `cosmic-panel 1.12.0` do Pop!_OS 26.04 LTS em um **System76 Bonobo WS** (Intel Core Ultra 9 275HX de 24 núcleos, NVIDIA GeForce RTX 5090 Laptop GPU driver `595.104.02`, 3840×2400 a 200% HiDPI, Linux `7.2.15`). A metodologia completa, a lista de threads `/proc/<pid>/task/*/comm`, tabelas de syscalls `strace -c`, prova de vazamento em 20 ciclos e comandos de auditoria reproduzíveis estão documentados em [`docs/PERFORMANCE.md`](./PERFORMANCE.md).

| Métrica | Orçamento alvo | Resultado medido ao vivo | Observações |
| :--- | :--- | :--- | :--- |
| **Tamanho do binário de release** | Compacto, zero libs de GPU | **`21.38 MiB`** (`22,417,632` B) | Fat LTO, stripped (incl. 11 idiomas Fluent / `14,289` chaves e `DeviceCapabilities`, `+4.31%` vs. linha de base de 1 idioma; `.deb` **`6.23 MiB`** / `6,537,296` B); `ldd` vincula apenas `libxkbcommon`, `libgcc_s`, `libm`, `libc` |
| **Threads ocioso fechado (sem GPU / RTD3)** | `<= 8` threads | **`8` threads** (`8` mín. / `8` máx.) | `TOKIO_WORKER_THREADS=1`, única thread de SO `pulse-poller`; `0` bibliotecas NVIDIA/CUDA mapeadas |
| **Threads ocioso fechado (NVML D0 ativa)** | Documentar delta exato | **`9` threads** | `+1` thread `cuda0000b00002d` do driver NVIDIA quando a dGPU permanece em PCI D0 ativa |
| **GPU oculta por espaço sem NVML** | GPU oculta pula NVML | **`0 kB` NVML / `8` threads** | Indicador de GPU ativado porém oculto por falta de espaço no painel mapeia `0` arquivos `.so` NVIDIA/CUDA (`28.44 MiB` RSS / `24.12 MiB` PSS) |
| **RSS ocioso fechado (sem GPU / RTD3)** | `< 30 MiB` | **`29.16 MiB`** VmRSS (`24.91 MiB` PSS) | `6.06 MiB` Anon, `360 kB` Shmem, `55` FDs; glibc `M_ARENA_MAX=2` |
| **RSS ocioso fechado (NVML D0 ativa)** | Documentar delta exato | **`49.24 MiB`** VmRSS (`44.78 MiB` PSS) | Delta de `+20.09 MiB` do driver NVIDIA (`+16.13 MiB` `RssAnon` + `libcuda.so`/`libnvidia-ml.so`), `464 kB` Shmem, `74` FDs |
| **CPU ocioso fechado (120 s)** | `< 0.5%` de 1 núcleo | **`0.083%`** sem GPU / **`0.108%`** D0 ativa | **`-23.1%`** / **`-13.4%`** em relação à linha de base pré-endurecimento na cadência de `2 s` com painel fechado |
| **Higiene em regime permanente (`strace`)** | `0` `execve`, `0` loops `timerfd` | **`0` `execve` de telemetria**, **`0` `timerfd_settime`** | `48.19` syscalls/s sem GPU (`888` `pread64` vs. `10` `openat` em `62.7 s`); apenas **`2` `ioctl`s NVML em `32.6 s`** (recuo de 15 s da ADR 0003) |
| **Prova de vazamento 20× abrir/fechar painel flutuante** | `0` vazamentos | **`0` vazamentos de threads, SHM e FDs** (20/20) | `9 ↔ 10 ↔ 9` threads, `464 ↔ 10,976 ↔ 464 kB` SHM, queda instantânea `114 → 83` FDs em `+0.3 s` (`5/5` verificados em `86c0533`); `~12.2 MiB` liberados por fechamento |
| **CPU com painel flutuante aberto (440 px @ 200% HiDPI)** | Medição honesta ao vivo | **`2.53%`** Resumo (`1 Hz`, **`-11.8%`**) | Pausado (`0 Hz`): `1.00%` (`0.25%` UI); 7 abas: **`0.58%–3.00%`** (**GPU `-31.6%`**, **Discos `-46.4%`**, **Energia `-30.1%`**); Configurações: **`0.60%`** |
| **Testes de estresse P0 de estouro e resiliência** | Zero travamentos / falhas / pânicos | **Todos APROVADOS** | Todas as 5 predefinições + 8 módulos em fonte Grande (`1,511/540 px`) + `Top→Left→Bottom→Right→Top` com Configurações abertas (`0` erros de painel/popup), além de 25 trocas de tema e recuperação de RON corrompido |

> [!NOTE]
> **Transparência de threads:** A pilha D-Bus própria do Pulse (`zbus 6.6.0`) é estritamente somente Tokio, com zero dependências de `async-io`/`blocking`; o único par de threads `async-io` + `blocking-1` pertence exclusivamente ao `a11y` upstream do `libcosmic` (`accesskit_unix@6c20249` → `zbus 5.19.0`). Consulte [`docs/PERFORMANCE.md`](./PERFORMANCE.md) para a lista completa de threads.

### Comparação honesta com o ecossistema

Cada monitor abaixo atende a um desktop ou filosofia de design distinta. Eis uma comparação arquitetural honesta de onde o Pulse se encaixa:

| Capacidade | **Pulse** (`cosmic-ext-applet-pulse`) | **Astra Monitor** *(GNOME)* | **Applets leves do COSMIC** *(ex.: `minimon`, baseados em `sysinfo`)* |
| :--- | :--- | :--- | :--- |
| **Desktop alvo** | Pop!_OS COSMIC™ 26.04+ nativo (`libcosmic` + Wayland) | GNOME Shell (GJS / GTK / Clutter) | Painel do COSMIC™ (`libcosmic`) |
| **Renderizador / Inicialização GPU** | Renderização por software `tiny-skia` (feature `wgpu` desativada) | Compositor do GNOME Shell (Clutter/Cogl) | Geralmente `libcosmic` padrão (`wgpu` / inicialização Vulkan) ou texto mínimo |
| **Ajuste de threads e heap em execução** | `TOKIO_WORKER_THREADS=1`, glibc `M_ARENA_MAX=2`, `malloc_trim(0)` | Executa dentro do processo JS `gnome-shell` | Geralmente runtime Tokio padrão escalado por núcleos |
| **Coleta de telemetria** | Rust de 3 camadas sensível ao barramento (`Hot` `OwnedFd`+`pread64` / `Warm` sob demanda / `ColdPush` D-Bus) | GJS + `libgtop` + sondagens periódicas de CLI/sysfs | Geralmente snapshots do crate `sysinfo` |
| **Zero subprocessos de telemetria** | Sim — estritamente zero shells / ferramentas CLI | Parcial (ferramentas auxiliares como `nvidia-smi` / `sensors` em alguns backends) | Geralmente sim (via `sysinfo`) |
| **Proteção NVIDIA RTD3 D3cold** | Verificação PCI `runtime_status` pré-init + recuo ocioso de 15 s ADR 0003 + descarte seguro D3cold | Coleta configurável / ferramenta externa | Frequentemente ausente ou acorda a dGPU ao coletar |
| **Diagnósticos profundos e sensores** | Resumo Bento em vidro fosco de 440 px + 7 abas (incl. `hwmon` completo, SMART, ZRAM/Zswap, Energia) | Menus flutuantes e gráficos ricos no GNOME | Barra superior compacta / resumo leve em popup |
| **Temas e acessibilidade** | Estúdio de cores RGBA/WCAG 2.1 integrado de 3 camadas, 13 paletas, pacotes RON/JSON, `a11y` | Amplas configurações de estilo no GNOME | Herda tema/destaque básico do COSMIC |
| **Postura de privilégios** | Estritamente somente leitura, zero `sudo`/Polkit, zero `X-HostWaylandDisplay`, Flatpak `--device=dri` | Extensão do GNOME Shell (no mesmo processo) | Varia conforme o applet |

---

## Instalação e início rápido

### 1. COSMIC Store / Flatpak (instalação em sandbox)

Assim que publicado em [`pop-os/cosmic-flatpak`](https://github.com/pop-os/cosmic-flatpak), pesquise por **Pulse** na **COSMIC Store**, ou adicione o repositório remoto Flatpak do COSMIC e instale pelo terminal:

```bash
flatpak remote-add --if-not-exists --user cosmic https://apt.pop-os.org/cosmic/cosmic.flatpakrepo
flatpak install cosmic io.github.fernandox7.CosmicExtAppletPulse
```

> [!NOTE]
> Dentro do sandbox Flatpak, o isolamento de namespaces de PID e montagens do Linux restringe as listas de processos `/proc/<pid>` e montagens do host. O Pulse mantém seu sandbox estritamente com privilégio mínimo (apenas `--device=dri`, zero `--filesystem=host` ou `--filesystem=/sys/*`) e exibe um discreto botão de um clique **Abrir Monitor do sistema** nessas visualizações. Se você deseja inspeção completa e sem sandbox de processos e montagens do host diretamente no Pulse, instale o pacote `.deb` nativo abaixo.

### 2. Pacote `.deb` nativo (telemetria completa do host)

Baixe o arquivo `.deb` mais recente e `SHA256SUMS` em [GitHub Releases](https://github.com/FernandoX7/cosmic-ext-applet-pulse/releases), verifique a soma de verificação e instale:

```bash
sha256sum -c SHA256SUMS --ignore-missing
sudo apt install ./cosmic-ext-applet-pulse_*.deb
```

Ou compile o `.deb` localmente a partir do código-fonte (requer [`cargo-deb`](https://github.com/kornelski/cargo-deb)):

```bash
just deb
sudo apt install ./target/debian/cosmic-ext-applet-pulse_*.deb
```

### 3. Compilação a partir do código-fonte e empacotamento offline para distribuições

Instale o Rust estável `>= 1.93` (`edition = "2024"`), [`just`](https://github.com/casey/just) e os cabeçalhos nativos de compilação do Pop!_OS:

```bash
sudo apt install build-essential pkg-config \
  libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev
```

Clone, compile o binário de release com fat-LTO (`just`) e instale em `~/.local` (padrão) ou em um prefixo personalizado:

```bash
git clone https://github.com/FernandoX7/cosmic-ext-applet-pulse.git
cd cosmic-ext-applet-pulse

# Build optimized release binary and install to ~/.local
just
just prefix="$HOME/.local" install

# Or install system-wide / uninstall
just prefix=/usr/local install
just uninstall
```

**Empacotadores de distribuições (`rootdir` / `DESTDIR` e empacotamento vendored offline):**

```bash
just vendor                                       # Bundle crates into vendor.tar (leaves .cargo/config.toml untouched)
just build-vendored                               # Build --release --frozen --offline
just rootdir=/tmp/pulse-pkg prefix=/usr install   # Stage binary, .desktop, SVGs, and metainfo.xml
```

### Adicionando o Pulse ao Painel ou Dock do COSMIC

1. Abra **Configurações do COSMIC** → **Área de trabalho** → **Painel** (ou **Dock**).
2. Clique em **Configurar applets do painel** → **Adicionar applet**.
3. Selecione **Pulse** e posicione-o na seção desejada do painel (**Início**, **Centro** ou **Fim**).

---

## Idiomas suportados

O Pulse inclui **11 idiomas completos LTR da Onda 1** (**`14,289` chaves Fluent validadas no total; `1,299` chaves por idioma**) embarcados via [`i18n-embed`](https://crates.io/crates/i18n-embed) e [Project Fluent](https://projectfluent.org/), junto com metadados `.desktop` e AppStream `metainfo.xml` em 11 idiomas e documentação traduzida em [`docs/i18n/`](..):

| Código | Idioma | Catálogo de UI | Documentação |
| :--- | :--- | :--- | :--- |
| `en` | Inglês (*English*, fallback canônico) | [`i18n/en/cosmic_ext_applet_pulse.ftl`](../../../i18n/en/cosmic_ext_applet_pulse.ftl) | [`README.md`](../../../README.md) |
| `de` | Alemão (*Deutsch*) | [`i18n/de/cosmic_ext_applet_pulse.ftl`](../../../i18n/de/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/de/README.md`](../de/README.md) |
| `es` | Espanhol (*Español*) | [`i18n/es/cosmic_ext_applet_pulse.ftl`](../../../i18n/es/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/es/README.md`](../es/README.md) |
| `fr` | Francês (*Français*) | [`i18n/fr/cosmic_ext_applet_pulse.ftl`](../../../i18n/fr/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/fr/README.md`](../fr/README.md) |
| `it` | Italiano (*Italiano*) | [`i18n/it/cosmic_ext_applet_pulse.ftl`](../../../i18n/it/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/it/README.md`](../it/README.md) |
| `ja` | Japonês (*日本語*) | [`i18n/ja/cosmic_ext_applet_pulse.ftl`](../../../i18n/ja/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ja/README.md`](../ja/README.md) |
| `ko` | Coreano (*한국어*) | [`i18n/ko/cosmic_ext_applet_pulse.ftl`](../../../i18n/ko/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ko/README.md`](../ko/README.md) |
| `pl` | Polonês (*Polski*) | [`i18n/pl/cosmic_ext_applet_pulse.ftl`](../../../i18n/pl/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pl/README.md`](../pl/README.md) |
| `pt-BR` | Português — Brasil (*Português (Brasil)*) | [`i18n/pt-BR/cosmic_ext_applet_pulse.ftl`](../../../i18n/pt-BR/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/pt-BR/README.md`](./README.md) |
| `ru` | Russo (*Русский*) | [`i18n/ru/cosmic_ext_applet_pulse.ftl`](../../../i18n/ru/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/ru/README.md`](../ru/README.md) |
| `zh-Hans` | Chinês simplificado (*简体中文*) | [`i18n/zh-Hans/cosmic_ext_applet_pulse.ftl`](../../../i18n/zh-Hans/cosmic_ext_applet_pulse.ftl) | [`docs/i18n/zh-Hans/README.md`](../zh-Hans/README.md) |

- **Negociação automática de idioma do desktop COSMIC:** Mapeia corretamente tags regionais do sistema (`zh-CN` / `zh-SG` → `zh-Hans`, `es-ES` / `es-MX` → `es`, `de-DE` → `de`, `fr-FR` → `fr`, `pt-BR`, `ru-RU` → `ru`, `pl-PL` → `pl`, `it-IT` → `it`, `ja-JP` → `ja`, `ko-KR` → `ko`) e carrega na memória apenas o idioma ativo mais o fallback em inglês (`+844 kB` de `RssAnon` medidos ao vivo em `de_DE.UTF-8`).
- **Verificação rigorosa em CI (`just check-i18n`):** Garante 100% de paridade de chaves e variáveis entre todos os 11 idiomas, plurais eslavos CLDR de 4 formas (`ru`, `pl`), limites em bytes UTF-8 de `PanelStr` (`<= 32` B) e `A11yStr` (`<= 64` B), preservação de marcas registradas e limites de largura do painel flutuante de `440 px`.

---

## Garantia estritamente somente leitura e de privilégio mínimo

O Pulse foi projetado em torno de fronteiras de segurança verificáveis e impostas por CI:

- **Telemetria estritamente somente leitura:** Lê apenas `/proc`, `/sys`, `libnvidia-ml.so.1` protegido por RTD3 e endpoints D-Bus somente leitura. Nunca grava em `/sys` ou em nós de controle de hardware.
- **Zero escalação de privilégios:** Nunca solicita `root`, `sudo`, `CAP_SYS_RAWIO` ou autenticação Polkit.
- **Zero subprocessos de telemetria:** Nunca invoca shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu` ou `ps`.
- **Zero `X-HostWaylandDisplay`:** `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omite completamente `X-HostWaylandDisplay`.
- **Sandbox Flatpak mínimo:** Usa apenas `--device=dri` (nunca `--device=all`, `--filesystem=/sys/*` ou `--filesystem=host`), limita `--share=network` estritamente à visibilidade de interfaces de rede do host em `/proc/net/dev` (zero sockets de saída) e envia alertas via `org.freedesktop.portal.Notification` sem permissões extras.

Consulte [`SECURITY.md`](./SECURITY.md) para a tabela completa de auditoria de `finish-args` do Flatpak, o modelo de ameaças e o SLA de relato privado de vulnerabilidades.

---

## Contribuição e desenvolvimento

Contribuições são muito bem-vindas! Todos os pull requests devem seguir as regras de originalidade *clean-room* do Pulse, os cabeçalhos SPDX, as invariantes arquiteturais e o **Developer Certificate of Origin (`git commit -s`)**.

### Comandos de verificação rápida

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests & 11-locale check-i18n
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just check-metainfo        # desktop-file-validate & appstreamcli validate --pedantic --no-net
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
just verify-agents         # Confirm zero drift across generated AI harness adapters
```

### Limites dos crates do workspace

| Crate | Licença | Escopo e dependências permitidas |
| :--- | :---: | :--- |
| [`crates/pulse-telemetry`](../../../crates/pulse-telemetry) | `MPL-2.0` | Motor headless de telemetria Linux em 3 camadas (`Hot` / `Warm` / `ColdPush`, 8 domínios de hardware, `RingBuffer`). **Zero** `libcosmic`, `iced`, `wgpu`, `sysinfo`, `regex`, `async-io` ou `blocking`. |
| [`crates/pulse-config`](../../../crates/pulse-config) | `MPL-2.0` | Esquema versionado `cosmic-config` v1 (RON), temas RGBA/WCAG em 3 camadas, `DeviceCapabilities` e `TopBarFitPlan`/`PollPlan`. **Apenas** `cosmic-config` (`macro`), `serde`, `ron` e `pulse-telemetry`. |
| [`crates/cosmic-ext-applet-pulse`](../../../crates/cosmic-ext-applet-pulse) | `GPL-3.0-only` | Binário do applet de painel do COSMIC: `pulse-poller`, barra superior sem oscilação, Resumo Bento em vidro fosco de 440 px, 7 abas, Configurações e Estúdio de cores, alertas via Portal e UI Fluent em 11 idiomas. |

### Adicionando um coletor de sensor ou tradução

- **Novo sensor de hardware / coletor:** Implemente um parser puro, somente leitura e testado por unidade em `crates/pulse-telemetry` (escolhendo corretamente a camada `Hot`, `Warm` ou `ColdPush` e verificando zero subprocessos/gravações), exponha qualquer flag de capacidade via `pulse_config::DeviceCapabilities`, conecte a visualização da UI usando chaves `fl!()` e meça o desempenho ao vivo com `cargo run --release -p pulse-telemetry --all-features --example dump`.
- **Nova tradução ou melhoria:** Edite os catálogos Fluent em `i18n/<locale>/cosmic_ext_applet_pulse.ftl` (ou os espelhos de documentação em `docs/i18n/<locale>/`), mantenha os termos de marca registrada literais e execute `just check-i18n && just test`.

### Índice da documentação

- [`CONTRIBUTING.md`](./CONTRIBUTING.md) — Configuração do ambiente de desenvolvimento, limites de crates, invariantes, guia de localização e política DCO
- [`SECURITY.md`](./SECURITY.md) — Modelo de ameaças, auditoria completa de `finish-args` do Flatpak e relato de vulnerabilidades
- [`docs/PERFORMANCE.md`](./PERFORMANCE.md) — Benchmarks ao vivo no Pop!_OS 26.04, lista de threads, auditoria `strace` e prova de vazamento em 20 ciclos
- [`docs/PUBLISHING.md`](./PUBLISHING.md) — Checklist de lançamento e distribuição (GitHub, `pop-os/cosmic-flatpak`, COSMIC Orbit)
- [`CHANGELOG.md`](./CHANGELOG.md) — Histórico completo de lançamentos

---

## Licenciamento e atribuição de marca registrada

Copyright © 2026 Fernando Ramirez.

- **`crates/cosmic-ext-applet-pulse`** é licenciado sob a **GNU General Public License v3.0 only (`GPL-3.0-only`)** — consulte [`LICENSE-GPL-3.0`](../../../LICENSE-GPL-3.0).
- **`crates/pulse-telemetry`** e **`crates/pulse-config`** são licenciados sob a **Mozilla Public License 2.0 (`MPL-2.0`)** — consulte [`LICENSE-MPL-2.0`](../../../LICENSE-MPL-2.0).

COSMIC™ é uma marca registrada da System76, Inc. O Pulse (`cosmic-ext-applet-pulse`) é um projeto comunitário independente e não é afiliado à System76, Inc. nem endossado por ela. Consulte [`NOTICE`](../../../NOTICE).
