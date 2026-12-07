# Taurilanzi D200X

[Português brasileiro](#português-brasileiro) · [English](#english)

## Português brasileiro

O Taurilanzi D200X 1.0.0 é a primeira versão estável deste fork independente do Taurilanzi, criado pela FS Tech Labs. Ele oferece suporte nativo à Ulanzi D200X e mantém a compatibilidade com a D200 original. Configure teclas LCD, encoders, tela horizontal, perfis e plugins Node.js e Python sem o Ulanzi Studio.

### Download e instalação

A release pública oferece o pacote x86_64 para Arch Linux e CachyOS e um AppImage x86_64. Os testes físicos ocorreram no CachyOS. O AppImage pode exigir x86-64-v3. Outras distribuições Linux ainda precisam de validação. [Release v1.0.0](https://github.com/pedrinhofps/taurilanzi/releases/tag/v1.0.0)

Baixe o pacote e o `SHA256SUMS.txt` da release. Confira o hash do pacote e instale:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt
sudo pacman -U taurilanzi-d200x-1.0.0-1-x86_64.pkg.tar.zst
```

Para o AppImage, verifique o hash e execute:

```bash
chmod +x Taurilanzi_1.0.0_amd64.AppImage
./Taurilanzi_1.0.0_amd64.AppImage
```

Feche o Ulanzi Studio e outras instâncias que estejam usando o dock antes de abrir o app. A primeira detecção da D200X pode exigir que você pressione um botão ou mova um encoder. Algumas imagens de bloqueio só podem ser exibidas enquanto o aplicativo estiver aberto devido aos limites do firmware.

### Atualização e perfis

O atualizador automático está desativado. Para atualizar, feche o aplicativo, faça uma cópia privada da pasta de dados do fork e instale o novo pacote ou substitua o AppImage. Os perfis e recursos ficam em `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x`. A instalação e a atualização do pacote preservam essa pasta. O Taurilanzi original usa sua própria pasta.

### Código-fonte e licenças

O pacote Arch foi compilado no commit `66557c7cc2ef85161df05607eb0d82ece2426fa3`. O `provenance-arch.json` registra o commit e os hashes do instalador e do código-fonte correspondente. O AppImage usa o executável do commit `0b6c87f3c45530d33d640295dd5812a34faa2c78` e quatro bibliotecas recompiladas. O `provenance-appimage.json` registra essas mudanças. A release reúne os arquivos de proveniência, fontes de dependências e avisos de terceiros. O aplicativo usa a licença AGPL-3.0-only. [Licença](LICENSE) · [Empacotamento](PACKAGING.md)

## English

Taurilanzi D200X 1.0.0 is the first stable version of this independent fork of Taurilanzi by FS Tech Labs. It adds native Ulanzi D200X support and retains compatibility with the original D200. Configure LCD keys, encoders, the wide display, profiles, and Node.js and Python plugins without Ulanzi Studio.

### Download and installation

The public release offers an x86_64 package for Arch Linux and CachyOS and an x86_64 AppImage. Hardware checks took place on CachyOS. The AppImage may require x86-64-v3. Other Linux distributions still need validation. [Release v1.0.0](https://github.com/pedrinhofps/taurilanzi/releases/tag/v1.0.0)

Download the package and `SHA256SUMS.txt` from the release. Verify the package hash and install:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt
sudo pacman -U taurilanzi-d200x-1.0.0-1-x86_64.pkg.tar.zst
```

For the AppImage, verify its hash and run:

```bash
chmod +x Taurilanzi_1.0.0_amd64.AppImage
./Taurilanzi_1.0.0_amd64.AppImage
```

Close Ulanzi Studio and any other instance using the dock before launching the app. First detection of the D200X may require pressing a button or turning an encoder. Firmware limits may prevent certain lock-screen images from appearing when the app is closed.

### Updates and profiles

Automatic updates are disabled. To update, close the app, make a private backup of the fork's data folder, and install the new package or replace the AppImage. Profiles and assets live in `${XDG_DATA_HOME:-$HOME/.local/share}/io.github.taurilanzi.d200x`. Package installation and updates preserve that directory. The original Taurilanzi uses its own data directory.

### Source and licenses

The Arch package was built from commit `66557c7cc2ef85161df05607eb0d82ece2426fa3`. The `provenance-arch.json` records the commit and the installer and matching source hashes. The AppImage uses the executable from commit `0b6c87f3c45530d33d640295dd5812a34faa2c78` and four rebuilt shared objects. The `provenance-appimage.json` records those changes. The release includes provenance, dependency source, and third-party notices. The app is licensed under AGPL-3.0-only. [License](LICENSE) · [Packaging](PACKAGING.md)

## Créditos / Credits

- Original Taurilanzi project by FS Tech Labs. [Upstream project](https://github.com/fstechlabs/taurilanzi) · [Original README](README.upstream.md)
- Independent D200X implementation and fork maintenance by pedrinhofps.
- Hardware testing by D200 and D200X users.
