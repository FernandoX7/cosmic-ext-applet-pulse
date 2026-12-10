# Política de Segurança

<p align="center">
  <a href="../../../SECURITY.md">English</a> |
  <a href="../de/SECURITY.md">Deutsch</a> |
  <a href="../es/SECURITY.md">Español</a> |
  <a href="../fr/SECURITY.md">Français</a> |
  <a href="../it/SECURITY.md">Italiano</a> |
  <a href="../ja/SECURITY.md">日本語</a> |
  <a href="../ko/SECURITY.md">한국어</a> |
  <a href="../pl/SECURITY.md">Polski</a> |
  <strong>Português (Brasil)</strong> |
  <a href="../ru/SECURITY.md">Русский</a> |
  <a href="../zh-Hans/SECURITY.md">简体中文</a>
</p>

## Versões suportadas

| Versão | Suportada |
| :--- | :--- |
| `0.1.x` | Sim |

Correções de segurança são aplicadas à linha de versão secundária atual e distribuídas via GitHub Releases (`.deb`) e `pop-os/cosmic-flatpak` (COSMIC Store).

---

## Arquitetura de segurança e modelo de ameaças

O Pulse é projetado desde a base como um applet de telemetria de hardware **estritamente somente leitura e de privilégio mínimo** para o desktop Pop!_OS COSMIC™.

### Invariantes essenciais de segurança

1. **Telemetria de hardware estritamente somente leitura (zero gravações, zero escalação):**
   - O Pulse lê pseudossistemas de arquivos padrão sem privilégios do kernel Linux (`/proc/*`, `/sys/class/*`, `/sys/devices/*`, `/sys/bus/pci/devices/*`), a biblioteca dinâmica `libnvidia-ml.so.1` (somente quando a GPU já está ativa em PCI D0, nunca acordando GPUs em D3cold) e propriedades/sinais D-Bus somente leitura.
   - O Pulse **nunca** solicita `root`, `sudo`, autenticação Polkit, `CAP_SYS_RAWIO` nem acesso de gravação em `/sys` ou nós de controle de hardware (sem curvas de ventoinha, ajuste de tensão, overclock ou alteração de perfis de energia).

2. **Zero subprocessos de telemetria:**
   - O Pulse **nunca** inicia shells ou utilitários de linha de comando externos (`nvidia-smi`, `sensors`, `smartctl`, `ip`, `iw`, `df`, `ps`, `lscpu`) para coletar telemetria. Toda a análise é implementada em Rust seguro para memória diretamente sobre arquivos do kernel, FDs (`pread64`), bindings C da NVML e chamadas D-Bus com `zbus 6` somente Tokio.

3. **Inicialização limitada e sanitizada do Monitor do sistema acionada pelo usuário:**
   - A única inicialização de processo externo no Pulse ocorre ao clicar no botão **Abrir Monitor do sistema** no rodapé do painel flutuante (padrão: `cosmic-monitor`, configurável pelo usuário via `system_monitor_command`).
   - Strings de comando são rejeitadas caso contenham caracteres NUL ou quebras de linha e são executadas diretamente via `execve` (dividindo espaços em branco ASCII em `argv` sem invocar shell).
   - Dentro do Flatpak, a execução usa `flatpak-spawn --host` com propagação de token de ativação XDG Wayland (`XDG_ACTIVATION_TOKEN` / `DESKTOP_STARTUP_ID`), e os processos filhos são colhidos de forma assíncrona via `pidfd_open` do Linux + `AsyncFd` do Tokio (`epoll`), com zero processos zumbis e zero threads extras de SO.

4. **Entrada `.desktop` de privilégio mínimo (zero `X-HostWaylandDisplay`):**
   - `data/io.github.fernandox7.CosmicExtAppletPulse.desktop` omite completamente `X-HostWaylandDisplay`, evitando escape privilegiado para o display do compositor Wayland.

5. **Permissões mínimas de sandbox Flatpak (impostas por CI):**
   - O manifesto Flatpak (`packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json`) compila estritamente offline (`CARGO_NET_OFFLINE=true`, `cargo --offline fetch/build --locked`), instala avisos de licença em `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` e é auditado a cada commit por `scripts/check-flatpak-sources.py` (`just check-flatpak-sources`).
   - O Pulse proíbe explicitamente `--device=all`, `--filesystem=host`, `--filesystem=home`, `--filesystem=/sys/*`, `--socket=x11`, `--socket=fallback-x11`, `--talk-name=org.freedesktop.Notifications` e a permissão não utilizada `--system-talk-name=org.freedesktop.UPower`.
   - As notificações de alerta da área de trabalho usam primeiro a interface XDG Portal sem permissões extras (`org.freedesktop.portal.Notification`), recorrendo a `org.freedesktop.Notifications` apenas em instalações nativas sem portal.

   **Inventário completo de `finish-args` do Flatpak (100% de paridade com o manifesto):**

   | Flag | Escopo | Justificativa estritamente somente leitura |
   | :--- | :--- | :--- |
   | `--share=ipc` | IPC do sandbox | Transporte de superfície em memória compartilhada Wayland (`softbuffer` / SHM) com o compositor. |
   | `--share=network` | Namespace de rede do host | Necessária estritamente para visibilidade do namespace de rede do host Linux, de modo que `/proc/net/dev` exponha contadores de bytes/pacotes das interfaces físicas, virtuais e VPN do host (sem isso, o bubblewrap isola o processo em um namespace somente loopback). **O Pulse abre zero sockets de saída e realiza zero requisições de rede, telemetria externa ou verificações de atualização.** |
   | `--socket=wayland` | Exibição | Renderização nativa do painel e do painel flutuante em vidro fosco no Wayland do COSMIC (zero fallback X11). |
   | `--device=dri` | Nó de GPU | Telemetria somente leitura de GPU/sysfs DRM e acesso a buffers Wayland (nunca `--device=all`). |
   | `--filesystem=xdg-config/cosmic:ro` | Config. COSMIC | Acompanhamento somente leitura do tema claro/escuro/alto contraste, cor de destaque e layout do painel do COSMIC. |
   | `--filesystem=xdg-config/cosmic/io.github.fernandox7.CosmicExtAppletPulse:create` | Config. Pulse | Persistência restrita estritamente às próprias configurações RON v1 `cosmic-config` do Pulse. |
   | `--talk-name=com.system76.CosmicSettingsDaemon` | D-Bus de sessão | Integração ao vivo com configurações e temas do desktop COSMIC. |
   | `--talk-name=com.system76.CosmicSettingsDaemon.*` | D-Bus de sessão | Subserviços ao vivo do daemon de configurações do COSMIC. |
   | `--talk-name=org.freedesktop.Flatpak` | D-Bus de sessão | Execução de `flatpak-spawn --host` acionada pelo usuário para abrir o Monitor do sistema do COSMIC (`cosmic-monitor`). |
   | `--system-talk-name=org.freedesktop.UDisks2` | D-Bus de sistema | Saúde SMART NVMe/ATA somente leitura e fallback de capacidade de unidades (cache TTL de 60 s). |
   | `--system-talk-name=com.system76.PowerDaemon` | D-Bus de sistema | Perfil de energia ativo, modo gráfico alternável e limites de carga do Pop!_OS em modo somente leitura. |
   | `--system-talk-name=org.freedesktop.UPower.PowerProfiles` | D-Bus de sistema | Consultas padrão somente leitura de perfil de energia e atualizações de sinal `ActiveProfile`. |
   | `--system-talk-name=net.hadess.PowerProfiles` | D-Bus de sistema | Fallback somente leitura para sistemas executando o `power-profiles-daemon` legado. |
   | `--system-talk-name=org.freedesktop.NetworkManager` | D-Bus de sistema | Metadados somente leitura do SSID Wi-Fi ativo, intensidade de sinal e taxa de bits negociada. |

6. **Endurecimento contra entradas não confiáveis:**
   - Pacotes de tema RON/JSON importados impõem um limite estrito de `64 KiB` (`MAX_THEME_BUNDLE_BYTES`), validação explícita da versão do esquema e análise pura e segura com zero execução de código.
   - Arquivos RON v1 corrompidos ou truncados do `cosmic-config` recorrem de forma limpa aos padrões validados sem gerar pânicos.
   - A cadeia de suprimentos de dependências é auditada continuamente em CI com `cargo-deny` (`advisories`, `licenses`, `sources`).

### Limites fora de escopo / fronteiras conhecidas da plataforma

- Dentro do Flatpak, o isolamento do namespace de PID do host limita a inspeção de `/proc/<pid>` e a visibilidade das montagens do host ao sandbox; o Pulse exibe um aviso explícito em linha e direciona o usuário ao Monitor do sistema do COSMIC ou ao pacote `.deb` nativo, em vez de solicitar escapes amplos como `--filesystem=host` ou `--talk-name`.
- Os valores locais de telemetria de hardware (carga da CPU, estatísticas de RAM, temperaturas, contadores de bytes de rede e SSID Wi-Fi quando há acesso de leitura ao NetworkManager) são exibidos apenas na sessão local do usuário; o Pulse realiza zero telemetria de rede, análises externas ou solicitações de verificação de atualização.

---

## Relatando uma vulnerabilidade

**Por favor, não relate vulnerabilidades de segurança por meio de Issues ou pull requests públicos no GitHub.**

Relate suspeitas de vulnerabilidades de forma privada usando **GitHub Security Advisories** no repositório canônico:

- **URL de relato privado:** [https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new](https://github.com/FernandoX7/cosmic-ext-applet-pulse/security/advisories/new)

Se possível, inclua:

- Versão afetada (ex.: `v0.1.0`) e método de instalação (Flatpak, `.deb` ou compilação a partir do código-fonte).
- Descrição clara da vulnerabilidade e do impacto de segurança (ex.: contorno de fronteira de privilégio, escape de sandbox, injeção de comando, falha/DoS no parser, aviso de dependência).
- Passos mínimos de reprodução ou entrada de prova de conceito (como um pacote RON/JSON malformado ou fixture de sysfs).

### SLA de resposta

- **Confirmação de recebimento:** Em até **72 horas** após o recebimento do relato.
- **Triagem e avaliação de severidade:** Em até **7 dias**.
- **Correção e divulgação coordenada:** Problemas Críticos/Altos são priorizados para uma versão de correção em **14–30 dias**, coordenada com o relator antes da publicação do aviso público. Os devidos créditos serão dados no aviso e no `CHANGELOG.md`, salvo se for solicitado anonimato.
