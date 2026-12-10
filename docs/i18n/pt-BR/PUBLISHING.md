# Publicando o Pulse (`cosmic-ext-applet-pulse`)

<p align="center">
  <a href="../../PUBLISHING.md">English</a> |
  <a href="../de/PUBLISHING.md">Deutsch</a> |
  <a href="../es/PUBLISHING.md">Español</a> |
  <a href="../fr/PUBLISHING.md">Français</a> |
  <a href="../it/PUBLISHING.md">Italiano</a> |
  <a href="../ja/PUBLISHING.md">日本語</a> |
  <a href="../ko/PUBLISHING.md">한국어</a> |
  <a href="../pl/PUBLISHING.md">Polski</a> |
  <strong>Português (Brasil)</strong> |
  <a href="../ru/PUBLISHING.md">Русский</a> |
  <a href="../zh-Hans/PUBLISHING.md">简体中文</a>
</p>

Este guia é o checklist canônico de lançamento para publicar o **Pulse** (`v0.1.0` e lançamentos futuros) preservando sua identidade permanente no GitHub, na COSMIC Store / `pop-os/cosmic-flatpak` e no COSMIC Orbit.

## Identidade canônica (não alterar)

| Campo | Valor permanente |
| :--- | :--- |
| **Nome de exibição** | `Pulse` (nunca `COSMIC Pulse`) |
| **Resumo** | `Hardware telemetry and sensor monitor for the COSMIC™ desktop` |
| **Pacote e binário** | `cosmic-ext-applet-pulse` |
| **App ID** | `io.github.fernandox7.CosmicExtAppletPulse` |
| **Repositório canônico** | `https://github.com/FernandoX7/cosmic-ext-applet-pulse` |
| **Licenças** | `GPL-3.0-only` (`crates/cosmic-ext-applet-pulse`), `MPL-2.0` (`crates/pulse-telemetry`, `crates/pulse-config`) |

> [!IMPORTANT]
> **Permanência do App ID:** Mesmo que o repositório GitHub venha a ser transferido para outro usuário ou organização no futuro, `APP_ID` **DEVE permanecer** `io.github.fernandox7.CosmicExtAppletPulse`. Renomear o App ID quebraria o estado `cosmic-config` dos usuários existentes (`~/.config/cosmic/io.github.fernandox7.CosmicExtAppletPulse/`), os caminhos de atualização do Flatpak, o histórico do AppStream e as entradas do applet no Painel do COSMIC.

---

## Verificação pré-lançamento

Antes de iniciar a Etapa 1, confirme que a branch `main` está limpa e que todas as verificações automatizadas passam localmente:

```bash
just verify-agents
just lint
just test
just check-metainfo
just check-flatpak-sources
! grep -qi "X-HostWaylandDisplay" data/io.github.fernandox7.CosmicExtAppletPulse.desktop
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
just deb
dpkg-deb -c target/debian/cosmic-ext-applet-pulse_*.deb
```

Garanta que `packaging/flatpak/cargo-sources.json` esteja regenerado e 100% sincronizado com o `Cargo.lock` final de lançamento:

```bash
just flatpak-sources
just check-flatpak-sources
```

Opcionalmente, verifique a compilação vendored offline para distribuições e execute `flatpak-builder-lint` sobre o manifesto e os metadados AppStream (consulte a observação da Etapa 2 para as mensagens específicas do Flathub esperadas no `manifest` antes de fixar `"commit"`):

```bash
just vendor && just build-vendored
flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json
flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
```

Confirme que `CHANGELOG.md` e `data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml` possuem versão (`0.1.0`) e data de lançamento (`2026-12-10`) idênticas.

---

## Etapa 1: Criar a tag `v0.1.0` e publicar o GitHub Release + artefato `.deb`

1. Garanta que sua branch local `main` contenha todos os commits mesclados de lançamento e tenha a árvore de trabalho limpa:

   ```bash
   git checkout main
   git status
   ```

2. Crie uma tag anotada (ou assinada com GPG/SSH) para `v0.1.0` e envie `main` junto com a tag para `https://github.com/FernandoX7/cosmic-ext-applet-pulse`:

   ```bash
   git tag -a v0.1.0 -m "Release Pulse v0.1.0"
   git push origin main v0.1.0
   ```

3. Compile o pacote `.deb` de lançamento e gere `SHA256SUMS`:

   ```bash
   just deb
   mkdir -p dist
   cp target/debian/cosmic-ext-applet-pulse_0.1.0*_amd64.deb dist/
   (cd dist && sha256sum cosmic-ext-applet-pulse_*.deb > SHA256SUMS)
   ```

4. Publique o GitHub Release `v0.1.0` em `FernandoX7/cosmic-ext-applet-pulse`:
   - Título: `Pulse v0.1.0`
   - Notas: Copie a seção `0.1.0` de [`CHANGELOG.md`](./CHANGELOG.md) e inclua os comandos rápidos de instalação para `.deb` e Flatpak.
   - Anexe ambos os arquivos de `dist/`:
     - `cosmic-ext-applet-pulse_0.1.0*_amd64.deb`
     - `SHA256SUMS`

   Ou via GitHub CLI:

   ```bash
   gh release create v0.1.0 \
     dist/cosmic-ext-applet-pulse_*.deb \
     dist/SHA256SUMS \
     --title "Pulse v0.1.0" \
     --notes-file /tmp/pulse-v0.1.0-notes.md
   ```

5. Registre o hash exato do commit Git de `v0.1.0` para a Etapa 2:

   ```bash
   git rev-parse v0.1.0^{commit}
   ```

---

## Etapa 2: Enviar PR do manifesto Flatpak para `pop-os/cosmic-flatpak` (`master`)

A COSMIC Store distribui applets comunitários do COSMIC por meio do repositório `pop-os/cosmic-flatpak`.

> [!CAUTION]
> **Política de PR manual (`pop-os/cosmic-flatpak`):**
> Conforme a política rigorosa de pull requests de `pop-os/cosmic-flatpak`, **Fernando DEVE escrever manualmente a descrição do PR, preencher o checklist do template de PR e redigir os commits assinados com DCO (`git commit -s`)** — **não** utilize texto gerado por LLM/IA para a descrição do PR, comentários ou mensagens de commit. O repositório `pop-os/cosmic-flatpak` exige certificar:
> 1. Conformidade com o **Developer Certificate of Origin (DCO)** (linha `Signed-off-by:` via `git commit -s`).
> 2. Conformidade com a **Política de Marca Registrada COSMIC™ da System76** (nome de exibição `Pulse`, nome de binário comunitário `cosmic-ext-`, atribuição adequada).
> 3. Preenchimento de todas as caixas de seleção em `.github/PULL_REQUEST_TEMPLATE.md` (checklists incompletos são fechados automaticamente).
> 4. Zero conteúdo gerado por LLM/IA na descrição ou nos comentários do PR fora do código-fonte e do manifesto do próprio aplicativo.

1. Faça um fork de `https://github.com/pop-os/cosmic-flatpak` e crie uma branch a partir de `master`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-flatpak.git
   cd cosmic-flatpak
   git checkout -b add-pulse-applet master
   ```

2. Copie o manifesto Flatpak do Pulse e as fontes Cargo offline para o layout de diretório `app/<app-id>/` esperado por `pop-os/cosmic-flatpak`:

   ```bash
   mkdir -p app/io.github.fernandox7.CosmicExtAppletPulse
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/io.github.fernandox7.CosmicExtAppletPulse.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   cp /path/to/cosmic-ext-applet-pulse/packaging/flatpak/cargo-sources.json \
      app/io.github.fernandox7.CosmicExtAppletPulse/
   ```

3. Fixe o SHA exato do commit de lançamento obtido na Etapa 1 em `app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json` junto com `"tag": "v0.1.0"` para que a fonte do manifesto seja imutável e reproduzível:

   ```json
   {
     "type": "git",
     "url": "https://github.com/FernandoX7/cosmic-ext-applet-pulse.git",
     "tag": "v0.1.0",
     "commit": "<40-char-sha-from-step-1>"
   }
   ```

   Confira novamente as invariantes de endurecimento do manifesto verificadas por `just check-flatpak-sources`:
   - `$schema` oficial (`flatpak-manifest.schema.json`), `CARGO_NET_OFFLINE: "true"`, `cargo --offline fetch --manifest-path Cargo.toml --locked --verbose` e `cargo --offline build --release --locked -p cosmic-ext-applet-pulse --verbose`.
   - Arquivos de licença instalados em `/app/share/licenses/io.github.fernandox7.CosmicExtAppletPulse/` (`LICENSE-GPL-3.0`, `LICENSE-MPL-2.0`, `NOTICE`).
   - `finish-args` de privilégio mínimo (apenas `--device=dri`, `--filesystem=xdg-config/cosmic:ro` + `:create` do Pulse, `--share=network` estritamente para visibilidade de NICs do host em `/proc/net/dev`, zero `--filesystem=/sys/*` ou `--filesystem=host`, zero `--socket=x11`, zero `org.freedesktop.Notifications`, zero `org.freedesktop.UPower` não utilizado).

4. Execute `flatpak-builder-lint` localmente no manifesto, nos metadados AppStream e (após uma compilação local de teste com `flatpak-builder`) no diretório de build ou no repositório OSTree exportado:

   ```bash
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest app/io.github.fernandox7.CosmicExtAppletPulse/io.github.fernandox7.CosmicExtAppletPulse.json
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder appstream /path/to/cosmic-ext-applet-pulse/data/io.github.fernandox7.CosmicExtAppletPulse.metainfo.xml
   flatpak run --command=flatpak-builder-lint org.flatpak.Builder builddir build-dir
   ```

   > [!NOTE]
   > **Mensagens específicas do Flathub esperadas no `flatpak-builder-lint`:** `appstream` encerra com código `0` (`pedantic: 1` devido ao App ID em camelCase). Como o `flatpak-builder-lint` é primariamente um linter voltado ao Flathub, `manifest` espera fixar `"commit"` junto a `"tag"` (o que resolve `module-cosmic-ext-applet-pulse-source-git-no-commit-with-tag`) e ainda relatará itens específicos do Flathub que são intencionais para a COSMIC Store (`pop-os/cosmic-flatpak`): `appid-url-not-reachable` (verifica `github.com/fernandox7/cosmicextappletpulse` sem hifens em vez de `cosmic-ext-applet-pulse`), `finish-args-only-wayland` (COSMIC exclusivamente Wayland) e `finish-args-flatpak-spawn-access` (`--talk-name=org.freedesktop.Flatpak` estritamente para a abertura do Monitor do sistema acionada pelo usuário).

5. Faça o commit com assinatura DCO (`-s`) e envie a branch do seu fork:

   ```bash
   git add app/io.github.fernandox7.CosmicExtAppletPulse/
   git commit -s -m "Add io.github.fernandox7.CosmicExtAppletPulse (Pulse 0.1.0)"
   git push -u origin add-pulse-applet
   ```

6. Abra um Pull Request contra a branch **`master`** de `pop-os/cosmic-flatpak`, preencha cada caixa de seleção em `.github/PULL_REQUEST_TEMPLATE.md` com suas próprias palavras e acompanhe as verificações de build no CI (`flatpak-builder` em `x86_64` e `aarch64`).

---

## Etapa 3: Enviar entrada de catálogo para o COSMIC Orbit (`orbit.system76.com/contribute/`)

1. Primeiro confirme que `main` foi enviada ao GitHub (Etapa 1) e que a URL bruta do ícone colorido responde com HTTP `200`:

   ```bash
   curl -fsSI \
     https://raw.githubusercontent.com/FernandoX7/cosmic-ext-applet-pulse/HEAD/data/icons/hicolor/scalable/apps/io.github.fernandox7.CosmicExtAppletPulse.svg
   ```

2. Revise as instruções de contribuição mais recentes em [https://orbit.system76.com/contribute/](https://orbit.system76.com/contribute/).

3. Faça um fork de `https://github.com/cosmic-ext-orbit/cosmic-ext-orbit.github.io` e adicione a entrada de catálogo do Pulse a partir de `packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json` em `data/submissions/`:

   ```bash
   git clone https://github.com/<your-fork>/cosmic-ext-orbit.github.io.git
   cd cosmic-ext-orbit.github.io
   git checkout -b add-pulse-applet
   cp /path/to/cosmic-ext-applet-pulse/packaging/cosmic-orbit/applet-github-fernandox7-cosmic-ext-applet-pulse.json \
      data/submissions/applet-github-fernandox7-cosmic-ext-applet-pulse.json
   git add data/submissions/applet-github-fernandox7-cosmic-ext-applet-pulse.json
   git commit -s -m "Add Pulse hardware telemetry applet"
   git push -u origin add-pulse-applet
   ```

4. Abra um Pull Request em `cosmic-ext-orbit/cosmic-ext-orbit.github.io` vinculando ao lançamento `v0.1.0` no GitHub e ao PR em `pop-os/cosmic-flatpak` da Etapa 2.

---

## Etapa 4: Ingressar na organização comunitária `cosmic-ext-orbit`

1. Apresente o **Pulse** no canal `#cosmic-utils` do Mattermost do Pop!_OS:
   - Canal: [https://chat.pop-os.org/pop-os/channels/cosmic-utils](https://chat.pop-os.org/pop-os/channels/cosmic-utils)
   - Compartilhe uma breve visão geral do Pulse (monitor nativo de telemetria de hardware e sensores em `libcosmic` 26.04+, estritamente somente leitura, NVML seguro para RTD3, orçamento ocioso fechado medido), capturas de tela, a URL do repositório GitHub (`https://github.com/FernandoX7/cosmic-ext-applet-pulse`) e links para os PRs de `pop-os/cosmic-flatpak` e COSMIC Orbit.

2. Entre em contato com **Eduardo Flores** ([https://edfloreshz.dev/](https://edfloreshz.dev/)) para manifestar interesse em ingressar na organização comunitária `cosmic-ext-orbit` no GitHub como contribuidor/mantenedor.

3. **Manter a hospedagem canônica sob `FernandoX7`:**
   - Continue hospedando o Pulse canonicamente em `https://github.com/FernandoX7/cosmic-ext-applet-pulse`.
   - Caso o repositório venha a ser transferido para `cosmic-ext-orbit` ou outra organização GitHub no futuro, **`APP_ID` DEVE permanecer `io.github.fernandox7.CosmicExtAppletPulse`** em `pulse-config`, `.desktop`, `metainfo.xml`, ícones e manifestos Flatpak para que as configurações `cosmic-config` dos usuários existentes, os applets do Painel do COSMIC e as atualizações do Flatpak nunca quebrem.
