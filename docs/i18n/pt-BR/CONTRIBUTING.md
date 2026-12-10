# Contribuindo com o Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../../CONTRIBUTING.md">English</a> |
  <a href="../de/CONTRIBUTING.md">Deutsch</a> |
  <a href="../es/CONTRIBUTING.md">Español</a> |
  <a href="../fr/CONTRIBUTING.md">Français</a> |
  <a href="../it/CONTRIBUTING.md">Italiano</a> |
  <a href="../ja/CONTRIBUTING.md">日本語</a> |
  <a href="../ko/CONTRIBUTING.md">한국어</a> |
  <a href="../pl/CONTRIBUTING.md">Polski</a> |
  <strong>Português (Brasil)</strong> |
  <a href="../ru/CONTRIBUTING.md">Русский</a> |
  <a href="../zh-Hans/CONTRIBUTING.md">简体中文</a>
</p>

Obrigado pelo seu interesse em contribuir com o **Pulse**, um applet de monitoramento de telemetria de hardware e sensores estritamente somente leitura para o desktop COSMIC™ (exclusivamente Pop!_OS 26.04+).

---

## Pré-requisitos

- **SO / Desktop alvo:** Pop!_OS COSMIC 26.04+ (`cosmic-panel` nativo em Wayland; sem fallback para GNOME, GTK ou X11).
- **Toolchain Rust:** Rust estável `>= 1.93` (`edition = "2024"`, `resolver = "3"`) com `rustfmt` e `clippy`.
- **Bibliotecas de compilação do sistema (Debian / Pop!_OS):**

  ```bash
  sudo apt install build-essential pkg-config \
    libxkbcommon-dev libwayland-dev libfontconfig1-dev libfreetype-dev \
    desktop-file-utils appstream
  ```

- **Ferramentas recomendadas para desenvolvedores:**
  - [`just`](https://github.com/casey/just) (`cargo install just --locked`)
  - [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) (`cargo install cargo-deny --locked`)
  - [`cargo-deb`](https://github.com/kornelski/cargo-deb) (`cargo install cargo-deb --locked`, opcional para compilações `.deb`)
  - Linkagem mais rápida opcional em `x86_64`: a instalação de `clang` e `mold` é detectada automaticamente pelo `justfile` sem fixá-los em `.cargo/config.toml`.

---

## Arquitetura do workspace e limites de crates

O Pulse impõe isolamento estrito entre crates para que a lógica de telemetria e configuração permaneça totalmente desacoplada de toolkits gráficos:

| Crate | Licença | Responsabilidade e limite de dependências |
| :--- | :--- | :--- |
| `crates/pulse-telemetry` | `MPL-2.0` | Telemetria de hardware Linux headless e estritamente somente leitura em 8 domínios (CPU, Memória/ZRAM, `hwmon`, NVIDIA NVML protegido por RTD3, Intel/AMD DRM, Armazenamento/SMART, Rede/Wi-Fi, Energia/Bateria). **Zero** dependências de `libcosmic`, `iced`, `wgpu`, `sysinfo` ou `regex`. A feature opcional `dbus` usa `zbus 6` somente Tokio. |
| `crates/pulse-config` | `MPL-2.0` | Esquema versionado `cosmic-config` v1 (RON), motor de temas RGBA/WCAG 2.1 em 3 camadas (13 paletas selecionadas + pacotes de tema RON/JSON), modelo `DeviceCapabilities` com zero syscalls e planejador de espaço/coleta `TopBarFitPlan` sensível à visibilidade. Depende **apenas** de `cosmic-config` (`macro`), `serde`, `ron` e `pulse-telemetry`. **Zero** dependências de GUI/`libcosmic`/`iced`. |
| `crates/cosmic-ext-applet-pulse` | `GPL-3.0-only` | Binário enxuto do applet de painel do COSMIC (`APP_ID = io.github.fernandox7.CosmicExtAppletPulse`): thread de SO `pulse-poller`, indicadores sem oscilação na barra superior, Resumo Bento em vidro fosco de 440 px, 7 abas de diagnóstico aprofundado, Estúdio de Configurações e Cores integrado, notificações via D-Bus Portal e localização Fluent (`i18n/`). |

---

## Invariantes arquiteturais e de política fixas

Pull requests que violem qualquer uma destas invariantes serão rejeitados:

1. **Pin exato do `libcosmic` e zero feature `wgpu`:**
   - `libcosmic` e `cosmic-config` estão fixados em `[workspace.dependencies]` na revisão do Pop!_OS 26.04 `3479b2fdd44c91d573628afd28888beefbb62ddc`.
   - `libcosmic` usa `default-features = false` com `["applet", "applet-token", "dbus-config", "multi-window", "tokio", "wayland", "winit", "a11y"]`. **Nunca** ative `"wgpu"` ou `"no-wgpu"`.
2. **Tokio em thread única e arenas glibc limitadas:**
   - `main()` define `TOKIO_WORKER_THREADS="1"` (a menos que explicitamente substituído pelo usuário) e `M_ARENA_MAX=2` antes de chamar `cosmic::applet::run`, e chama `malloc_trim(0)` ao fechar o painel flutuante. Não crie pools de threads em segundo plano ilimitados.
3. **`zbus 6` somente Tokio:**
   - `zbus` deve permanecer com `default-features = false, features = ["tokio"]`. Nunca introduza `async-io` ou `blocking`.
4. **Telemetria estritamente somente leitura e zero escalação de privilégios:**
   - **Nunca** inicie subprocessos (`Command`, shells, `nvidia-smi`, `sensors`, `smartctl`, `lscpu`) para telemetria.
   - **Nunca** solicite `sudo`, Polkit ou grave em `/sys` / nós de controle de hardware (sem ajuste de curvas de ventoinha, sem overclock, sem alteração de perfis de energia).
   - **Nunca** acorde uma GPU NVIDIA suspensa em RTD3 (`power/runtime_status != "active"` deve pular o NVML; preserve o recuo ocioso da ADR 0003 e a semântica segura de descarte em D3cold).
   - Nunca mantenha FDs persistentes abertos em barramentos `hwmon` lentos (I2C/NVMe/ACPI); mantenha limpas as camadas `Hot` (`OwnedFd` + `pread`) vs. `Warm` (abertura sob demanda) vs. `ColdPush` (D-Bus / cache com TTL).
5. **Entrada `.desktop` e permissões Flatpak de privilégio mínimo:**
   - **Nunca** adicione `X-HostWaylandDisplay` a `data/io.github.fernandox7.CosmicExtAppletPulse.desktop`.
   - Mantenha as permissões do Flatpak mínimas (`--device=dri`, nunca `--device=all` ou `--filesystem=/sys/*`).
6. **Conformidade de marca registrada (`NOTICE`):**
   - Mantenha o nome de exibição `Pulse` (nunca `COSMIC Pulse`), o prefixo de pacote/binário `cosmic-ext-`, o resumo `"Hardware telemetry and sensor monitor for the COSMIC™ desktop"` e o `APP_ID = io.github.fernandox7.CosmicExtAppletPulse` permanente.

---

## Originalidade *clean-room* e cabeçalhos SPDX

- Todo código, shaders/canvases, ícones e documentação devem ser **trabalho original *clean-room***. **Não** copie código ou ativos de repositórios da System76, extensões do GNOME (como o Astra Monitor) ou applets de terceiros.
- Todo arquivo-fonte `.rs` **deve** começar com o identificador SPDX e o cabeçalho de direitos autorais correspondentes:
  - Em `crates/cosmic-ext-applet-pulse/`:
    ```rust
    // SPDX-License-Identifier: GPL-3.0-only
    // Copyright (C) 2026 Fernando Ramirez
    ```
  - Em `crates/pulse-telemetry/` e `crates/pulse-config/`:
    ```rust
    // SPDX-License-Identifier: MPL-2.0
    // Copyright (C) 2026 Fernando Ramirez
    ```
- Todos os novos crates de terceiros devem passar em `cargo deny check` de acordo com a lista de licenças compatíveis com GPL-3.0-only / MPL-2.0 definida em `deny.toml`.

---

## Contribuições de localização (`i18n/` e `docs/i18n/`)

### Localização de interface (`i18n/`)

O Pulse usa o [Project Fluent](https://projectfluent.org/) via `i18n-embed` e `rust-embed` com 11 catálogos de tradução LTR da Onda 1 armazenados em `i18n/<lang>/cosmic_ext_applet_pulse.ftl` (`en`, `de`, `es`, `fr`, `pt-BR`, `ru`, `zh-Hans`, `pl`, `it`, `ja`, `ko`; `14,289` chaves no total; `1,299` chaves por idioma).

Para adicionar ou melhorar uma tradução da interface:

1. Copie `i18n/en/cosmic_ext_applet_pulse.ftl` para `i18n/<bcp47-locale>/cosmic_ext_applet_pulse.ftl` (ou edite um catálogo existente em `i18n/`).
2. Traduza os valores das mensagens preservando literalmente as chaves Fluent, os marcadores de variável `{ $variable }` e os termos de marca/marca registrada (`Pulse`, `COSMIC™`, `Pop!_OS`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`, `System76`).
3. Mantenha rótulos curtos do painel, títulos de abas e selos concisos para respeitar os limites de `PanelStr` (`<= 32` B), `A11yStr` (`<= 64` B) e a largura de `440 px` do painel flutuante.
4. Execute `just check-i18n` e `just test` para verificar se todos os catálogos FTL são analisados sem erros, com 100% de paridade de chaves/variáveis e zero problemas de formatação.

Ao adicionar novas strings voltadas ao usuário em `crates/cosmic-ext-applet-pulse/src/`, sempre adicione a chave em `i18n/en/cosmic_ext_applet_pulse.ftl` (mantendo todos os 11 idiomas sincronizados) e referencie-a por meio da macro `fl!()` em vez de fixar literais em inglês no código.

### Traduções de documentação (`docs/i18n/`)

A documentação canônica em inglês fica na raiz do repositório (`README.md`, `CONTRIBUTING.md`, `SECURITY.md`) e em `docs/` (`PERFORMANCE.md`, `PUBLISHING.md`). Os espelhos traduzidos da documentação ficam em `docs/i18n/<locale>/` para todos os 10 idiomas não ingleses da Onda 1 (`de`, `es`, `fr`, `it`, `ja`, `ko`, `pl`, `pt-BR`, `ru`, `zh-Hans`).

Para contribuir com ou atualizar uma tradução de documentação:

1. Use o arquivo canônico em inglês correspondente como fonte oficial de verdade.
2. Preserve literalmente todos os blocos de código, comandos de shell, flags de CLI, valores empíricos de benchmark, diagramas Mermaid e nomes de marca/marca registrada (`Pulse`, `COSMIC™`, `Pop!_OS`, `System76`, `Flatpak`, `UDisks2`, `NVIDIA`, `AMD`, `Intel`, `NVML`).
3. Mantenha os links relativos válidos a partir de `docs/i18n/<locale>/` (por exemplo, `../../../data/screenshots/...`, `../../../NOTICE`, `../../../README.md` e links irmãos `../<other-locale>/...` na barra de seleção de idiomas).
4. Envie commits focados e assinados com DCO no formato `docs(i18n): ...`.

---

## Fluxo de verificação

Execute a suíte completa de verificação antes de abrir um pull request:

```bash
just check                 # Type-check all workspace crates and targets
just test                  # Workspace tests, pulse-telemetry --all-features, guardrail tests, and check-i18n
just check-i18n            # Strict 11-locale Fluent catalog audit (--require-all)
just lint                  # cargo fmt --check, clippy -D warnings, and cargo-deny license/advisory audit
just verify-agents         # Confirm zero drift across generated AI harness adapters
just check-metainfo        # Validate .desktop entry and AppStream metainfo.xml (--pedantic --no-net)
just check-flatpak-sources # Verify 100% Cargo.lock <-> Flatpak parity, manifest hardening & COSMIC Orbit schema
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

### Empacotamento offline e verificação de instalação em staging

Para empacotadores de distribuições e testes de lançamento, o `justfile` oferece suporte a empacotamento Cargo vendored offline (`vendor.tar` com `vendor/config.toml`, deixando `.cargo/config.toml` intacto) e instalações em staging via `rootdir`, `DESTDIR` e `prefix`:

```bash
just vendor                                       # Create offline vendor.tar from Cargo.lock
just build-vendored                               # Build release binary --frozen --offline
just rootdir=/tmp/pulse-root prefix=/usr install  # Stage binary, .desktop, SVGs, and metainfo.xml
```

Se você modificar arquitetura, invariantes, receitas ou definições em `.agents/`, atualize apenas `AGENTS.md` (mantendo-o abaixo de 10 KB) e `.agents/` — nunca edite manualmente `.claude/`, `.codex/`, `.opencode/` ou `opencode.jsonc` — e em seguida execute `just sync-agents && just verify-agents`.

---

## Convenções de commit e Developer Certificate of Origin (DCO)

1. **Conventional Commits:** Inicie os títulos de commit com um tipo claro e escopo opcional:
   - `feat(telemetry): ...`, `fix(applet): ...`, `perf(ui): ...`, `i18n(es): ...`, `docs(readme): ...`, `ci: ...`, `chore(packaging): ...`
2. **Assinatura DCO (obrigatória):** Todo commit deve incluir uma linha `Signed-off-by:` atestando que você tem o direito legal de contribuir com o trabalho sob as licenças do Pulse (`GPL-3.0-only` / `MPL-2.0`):

   ```bash
   git commit -s -m "feat(telemetry): add AMD Zen 5 Tccd fallback parser"
   ```

3. Mantenha os pull requests focados em uma única responsabilidade, inclua testes unitários para alterações em parsers/configuração/estado da UI e documente qualquer impacto de desempenho em threads ociosas, RSS ou ativações de CPU.
