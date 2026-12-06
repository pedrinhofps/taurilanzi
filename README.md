# Taurilanzi — D200X Support

![License](https://img.shields.io/badge/license-AGPL--3.0-blue)
![Linux](https://img.shields.io/badge/Linux-Supported-success)
![Windows](https://img.shields.io/badge/Windows-Supported-success)
![D200X](https://img.shields.io/badge/Ulanzi-D200X-orange)
![Version](https://img.shields.io/badge/version-1.0.0-blue)

[Português Brasileiro](#português-brasileiro) | [English](#english)

## Português Brasileiro

Uma versão independente do Taurilanzi, desenvolvida com foco no suporte nativo à Ulanzi D200X em Linux e Windows, mantendo a compatibilidade com a D200 original.

### Funcionalidades

- Suporte nativo à Ulanzi D200X.
- Compatibilidade com a Ulanzi D200 original.
- Detecção automática de dispositivos.
- Botões físicos configuráveis.
- Encoders com ações independentes para rotação e pressionamento.
- Suporte às teclas LCD e ao display horizontal.
- Compatibilidade com plugins Node.js e Python.
- Property Inspector.
- Tradução em português brasileiro.
- Sincronização com a nuvem.
- Perfis personalizáveis.
- Controle de brilho e tela de bloqueio personalizada.
- Correções de estabilidade e comunicação USB.
- Funcionamento sem necessidade do Ulanzi Studio.

### Downloads

[Baixar Taurilanzi — 1.0.0](https://github.com/pedrinhofps/taurilanzi/releases/tag/v1.0.0)

| Sistema | Formato |
| --- | --- |
| Windows x64 | Instalador EXE |
| Arch Linux / CachyOS | Pacote PKG.TAR.ZST |
| Linux x86_64 | AppImage |

### Compatibilidade

| Dispositivo | CachyOS | Windows x64 |
| --- | --- | --- |
| Ulanzi D200X | Validado | Validado |
| Ulanzi D200 | Validado | Não testado |

### Instalação

**Arch Linux / CachyOS**

```bash
sudo pacman -U taurilanzi-d200x-1.0.0-1-x86_64.pkg.tar.zst
```

**Linux AppImage**

```bash
chmod +x Taurilanzi_1.0.0_amd64.AppImage
./Taurilanzi_1.0.0_amd64.AppImage
```

**Windows**

Baixe e execute o instalador EXE disponibilizado nas releases.

### Observações importantes

- Encerre o Ulanzi Studio antes de executar o Taurilanzi.
- A primeira identificação da D200X pode exigir interação com um botão ou encoder da base.
- O instalador Windows não possui assinatura digital comercial.
- Requer o [Microsoft Visual C++ Redistributable x64](https://aka.ms/vc14/vc_redist.x64.exe), instalado separadamente.
- O AppImage foi validado no CachyOS. Outras distribuições ainda não foram testadas.
- A compatibilidade de perfis com outras implementações da D200X não é garantida.
- Imagens de bloqueio que excedam as limitações do firmware podem funcionar somente enquanto o aplicativo estiver aberto.
- O atualizador automático oficial está desabilitado nesta versão.

---

## English

An independent Taurilanzi fork focused on native Ulanzi D200X support for Linux and Windows while maintaining compatibility with the original D200.

### Features

- Native Ulanzi D200X support.
- Original Ulanzi D200 compatibility.
- Automatic device identification.
- Configurable physical buttons.
- Independent encoder rotation and press actions.
- LCD keys and wide display support.
- Node.js and Python plugin compatibility.
- Property Inspector support.
- Brazilian Portuguese localization.
- Cloud synchronization.
- Customizable profiles.
- Brightness control and custom lock screens.
- Stability and USB communication fixes.
- No Ulanzi Studio required.

### Downloads

[Download Taurilanzi — 1.0.0](https://github.com/pedrinhofps/taurilanzi/releases/tag/v1.0.0)

| Operating system | Package |
| --- | --- |
| Windows x64 | EXE installer |
| Arch Linux / CachyOS | PKG.TAR.ZST |
| Linux x86_64 | AppImage |

### Tested compatibility

| Device | CachyOS | Windows x64 |
| --- | --- | --- |
| Ulanzi D200X | Tested | Tested |
| Ulanzi D200 | Tested | Not tested |

### Known limitations

- Initial D200X identification may require input from a physical button or encoder.
- The Windows installer is unsigned.
- Requires the [Microsoft Visual C++ Redistributable x64](https://aka.ms/vc14/vc_redist.x64.exe), installed separately.
- The AppImage has been tested on CachyOS only.
- Profile compatibility with other D200X implementations is not guaranteed.
- Some custom lock-screen images may require the application to remain running due to firmware archive limitations.
- Official automatic updates are disabled in this fork.
- Close Ulanzi Studio before starting Taurilanzi.

### Development status

This is an independent fork maintained primarily for personal use. Updates are provided as needed, without a guaranteed release schedule.

## Credits / Créditos

- Original Taurilanzi project: FS Tech Labs.
- Independent D200X implementation and fork maintenance: pedrinhofps.
- Hardware testing: independent D200 and D200X users.

Original project: https://github.com/fstechlabs/taurilanzi

[Original README](README.upstream.md)

## License / Licença

GNU Affero General Public License v3.0 (AGPL-3.0-only).

Original copyright notices and attribution are preserved.

This project is not affiliated with or endorsed by Ulanzi or Mirabox.
