# Taurilanzi D200X

[Português brasileiro](#português-brasileiro) · [English](#english) · [Instalação / Installation](#instalação-installation) · [Release v1.0.0](https://github.com/pedrinhofps/taurilanzi/releases/tag/v1.0.0)

## Downloads · v1.0.0

| Plataforma · Platform | Download direto · Direct download | Versão · Version |
|---|---|---|
| **Windows x64** | **[Instalador · Setup EXE](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi-D200X_1.0.0_x64-setup.exe)** | 1.0.1 |
| **Linux x86_64** | **[AppImage](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi_1.0.0_amd64.AppImage)** | 1.0.0 |
| **Arch Linux / CachyOS x86_64** | **[Pacote Arch · Arch package](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst)** | 1.0.0-2 |
| Fontes e licenças · Sources and licenses | [Taurilanzi-1.0.0-Sources-and-Licenses.zip](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/Taurilanzi-1.0.0-Sources-and-Licenses.zip) | |
| Verificação · Verification | [SHA256SUMS.txt](https://github.com/pedrinhofps/taurilanzi/releases/download/v1.0.0/SHA256SUMS.txt) | |

## Português brasileiro

O Taurilanzi D200X 1.0.0 é a primeira versão estável deste fork independente do Taurilanzi, criado pela FS Tech Labs. Ele oferece suporte nativo à Ulanzi D200X e mantém a compatibilidade com a D200 original. Configure teclas LCD, encoders, tela horizontal, perfis e plugins Node.js e Python sem o Ulanzi Studio.

Na D200X, configure **Pressionar** diretamente nos botões físicos. Nos encoders, escolha **Pressionar**, giro à esquerda ou giro à direita. A opção **Soltar** saiu do editor desses controles. A pressão longa e os eventos internos `keyDown` e `keyUp` continuam disponíveis.

**Windows x64** · A versão interna é **1.0.1**. O novo instalador NSIS contém o mesmo executável aprovado em teste físico com a D200X. Se faltar o Visual C++ v14 x64, o instalador oferece o download direto da Microsoft, verifica o arquivo e abre a instalação oficial com sua autorização. O EXE do Taurilanzi não tem assinatura Authenticode.

**Linux** · Prefira o pacote nativo no Arch Linux e no CachyOS. O AppImage pode exigir FUSE 2 e uma CPU x86-64-v3. Os dois formatos desta revisão passaram nos testes com a D200X virtual. A validação física no Linux continua pendente.

Feche o Ulanzi Studio e outras instâncias que estejam usando o dock antes de abrir o app. A primeira detecção da D200X pode exigir que você pressione um botão ou mova um encoder. Algumas imagens de bloqueio só podem ser exibidas enquanto o aplicativo estiver aberto devido aos limites do firmware.

### Atualização e perfis

As atualizações são manuais. Antes de atualizar, encerre o app pela bandeja e faça uma cópia privada de `%APPDATA%\io.github.taurilanzi.d200x` no Windows ou de `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x` no Linux. Instale a nova versão ou substitua o AppImage no mesmo caminho. O Taurilanzi original usa outra pasta. Os dois formatos Linux compartilham perfis e recursos. Use apenas um deles por vez.

### Código-fonte e licenças

O ZIP da tabela contém as fontes correspondentes, dependências, licenças, avisos de terceiros, receitas, patches e proveniência. Consulte `linux/` e `windows/` para as compilações atuais e `previous-linux/` para os materiais anteriores. Os arquivos automáticos da tag `v1.0.0` contêm uma revisão anterior.

[Licença AGPL-3.0-only](LICENSE) · [Empacotamento e permissões USB](PACKAGING.md)

## English

Taurilanzi D200X 1.0.0 is the first stable version of this independent fork of Taurilanzi by FS Tech Labs. It adds native Ulanzi D200X support and retains compatibility with the original D200. Configure LCD keys, encoders, the wide display, profiles, and Node.js and Python plugins without Ulanzi Studio.

On the D200X, configure **Press** directly on physical buttons. Encoders support **Press**, rotate left and rotate right. The editor no longer offers **Release** for these controls. Long presses and internal `keyDown` and `keyUp` events are preserved.

**Windows x64** · The internal version is **1.0.1**. The new NSIS installer includes the same executable that passed physical D200X testing. If Visual C++ v14 x64 is missing, setup offers to download it directly from Microsoft, verifies the file and opens Microsoft's installer with your consent. The Taurilanzi setup EXE has no Authenticode signature.

**Linux** · Prefer the native package on Arch Linux and CachyOS. The AppImage may require FUSE 2 and an x86-64-v3 CPU. Both Linux formats passed virtual D200X tests for this revision. Physical testing on Linux is pending.

Close Ulanzi Studio and any other instance using the dock before launching the app. First detection of the D200X may require pressing a button or turning an encoder. Firmware limits may prevent certain lock-screen images from appearing when the app is closed.

### Updates and profiles

Updates are manual. Before upgrading, quit the app from the tray and make a private backup of `%APPDATA%\io.github.taurilanzi.d200x` on Windows or `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x` on Linux. Install the new version or replace the AppImage at the same path. The original Taurilanzi uses a separate directory. Both Linux formats share profiles and assets. Use only one at a time.

### Source and licenses

The ZIP in the table contains corresponding source, dependencies, licenses, third-party notices, build recipes, patches and provenance. See `linux/` and `windows/` for the current builds and `previous-linux/` for earlier materials. GitHub's automatic `v1.0.0` tag archives contain an older revision.

[AGPL-3.0-only license](LICENSE) · [Packaging and USB permissions](PACKAGING.md)

## Instalação (Installation)

Baixe o instalador e `SHA256SUMS.txt` na mesma pasta. Continue apenas se a verificação indicar `OK` para o arquivo escolhido.

Save the installer and `SHA256SUMS.txt` in the same folder. Continue only if verification reports `OK` for the selected file.

### Windows x64 (PowerShell)

```powershell
$file = 'Taurilanzi-D200X_1.0.0_x64-setup.exe'
$expected = @(Get-Content -LiteralPath '.\SHA256SUMS.txt' | Where-Object { ($_ -split '\s+', 2)[1] -in @($file, "*$file") })
if ($expected.Count -ne 1 -or (Get-FileHash -Algorithm SHA256 -LiteralPath $file).Hash -ne ($expected[0] -split '\s+')[0]) {
    throw 'SHA-256 inválido ou ausente / Invalid or missing SHA-256'
}
"SHA-256 OK  $file"
```

Abra o EXE verificado e siga as instruções. · Open the verified EXE and follow the prompts.

### Linux x86_64

```sh
sha256sum --ignore-missing -c SHA256SUMS.txt
```

**Arch Linux / CachyOS**

```sh
sudo pacman -U ./taurilanzi-d200x-1.0.0-2-x86_64.pkg.tar.zst
```

**AppImage**

```sh
chmod +x Taurilanzi_1.0.0_amd64.AppImage
./Taurilanzi_1.0.0_amd64.AppImage
```

## Créditos / Credits

- Original Taurilanzi project by FS Tech Labs. [Upstream project](https://github.com/fstechlabs/taurilanzi) · [Original README](README.upstream.md)
- Independent D200X implementation and fork maintenance by pedrinhofps.
- Hardware testing by D200 and D200X users.
