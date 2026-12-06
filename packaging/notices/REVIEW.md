# Taurilanzi 1.0.0 redistribution review

The Linux x64 locked build inventory originally flagged 59 dependencies with no separate notice file. The generator now supplies recovered upstream notices for 32 entries (24 Rust and eight frontend), preserves eight notices from package READMEs, and records the CC0 option for two Type-Fest versions. Forty-three entries now carry licensing material. Sixteen remain flagged for the final payload review. The installed dependency graph also includes build and test inputs.

## Obligations by license

| Declared license | What to preserve when conveying covered material |
| --- | --- |
| MIT, ISC | Keep the applicable copyright and permission notices. |
| BSD-2-Clause, BSD-3-Clause | Keep the copyright, conditions and disclaimer in source and accompanying binary materials. BSD-3-Clause also restricts use of upstream names for endorsement. |
| Apache-2.0 | Include the license, preserve applicable attribution and upstream NOTICE material, and mark modified files as required by §4. |
| MIT OR Apache-2.0 | Either grant is available. The recovered materials retain both texts when provided by upstream. |
| MPL-2.0 | Keep notices in source and tell binary recipients how to obtain the exact MPL-covered source, including any local modifications. The generated notice links the versioned crate archives. [Mozilla MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) |
| CC-BY-3.0, CC-BY-4.0 | Preserve upstream attribution, the license reference and applicable source and notice information. Indicate changes as required. [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/legalcode) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode) |
| CC0-1.0, MIT OR CC0-1.0 | CC0 has no attribution condition. The generator identifies CC0 as the chosen option for the two Type-Fest versions and preserves any available notices. [CC0](https://creativecommons.org/publicdomain/zero/1.0/legalcode) |

## The 59 flagged entries

Each row uses the declared registry license, with the package README supplying the declaration for `css-value`. Exact recovered upstream references and filenames are in [sources.json](sources.json). The Stylo source carries MPL headers and the supplement supplies the [Mozilla license text](https://www.mozilla.org/en-US/MPL/2.0/).

| Dependency | License | Result |
| --- | --- | --- |
| `alloc-stdlib@0.3.0` | BSD-3-Clause | Upstream text restored. |
| `dasp_sample@0.11.0` | MIT OR Apache-2.0 | Upstream text restored. |
| `dlopen2_derive@0.4.3` | MIT | Upstream text restored. |
| `dlopen2@0.8.2` | MIT | Upstream text restored. |
| `Inflector@0.11.4` | BSD-2-Clause | Upstream text restored. |
| `libappindicator-sys@0.9.0` | Apache-2.0 OR MIT | Upstream text restored. |
| `selectors@0.38.0` | MPL-2.0 | Upstream text restored. |
| `specta-macros@2.0.0-rc.26` | MIT | Upstream text restored. |
| `specta-serde@0.0.13` | MIT | Upstream text restored. |
| `specta-typescript@0.0.13` | MIT | Upstream text restored. |
| `specta-util@0.0.13` | MIT | Upstream text restored. |
| `specta@2.0.0-rc.26` | MIT | Upstream text restored. |
| `symphonia-bundle-flac@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-bundle-mp3@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-codec-aac@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-codec-pcm@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-codec-vorbis@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-core@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-format-isomp4@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-format-ogg@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-format-riff@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-metadata@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia-utils-xiph@0.5.5` | MPL-2.0 | Upstream text restored. |
| `symphonia@0.5.5` | MPL-2.0 | Upstream text restored. |
| `tauri-plugin@2.7.2` | Apache-2.0 OR MIT | Upstream text restored. |
| `@cloudflare/kv-asset-handler@0.4.2` | MIT OR Apache-2.0 | Nitro Cloudflare server preset. Final payload check pending. |
| `@esbuild/linux-x64@0.28.2` | MIT | esbuild native build tool. Final payload check pending. |
| `@napi-rs/lzma-linux-x64-gnu@1.5.1` | MIT | Native build dependency. Final payload check pending. |
| `@oxc-parser/binding-linux-x64-gnu@0.102.0` | MIT | Oxc native build parser. Final payload check pending. |
| `@oxc-parser/binding-linux-x64-musl@0.102.0` | MIT | Oxc native build parser. Final payload check pending. |
| `@parcel/watcher-wasm@2.6.0` | MIT | Upstream text restored. |
| `@polka/url@1.0.0-next.29` | MIT | Upstream text restored. |
| `@promptbook/utils@0.69.5` | CC-BY-4.0 | License or attribution preserved from package README. |
| `@puppeteer/browsers@2.13.2` | Apache-2.0 | Upstream text restored. |
| `@rolldown/binding-linux-x64-gnu@1.2.15` | MIT | Rolldown native build tool. Final payload check pending. |
| `@rolldown/binding-linux-x64-musl@1.2.15` | MIT | Rolldown native build tool. Final payload check pending. |
| `@rollup/plugin-inject@5.0.5` | MIT | Upstream text restored. |
| `@rollup/rollup-linux-x64-gnu@4.64.12` | MIT | Rollup native build tool. Final payload check pending. |
| `@rollup/rollup-linux-x64-musl@4.64.12` | MIT | Rollup native build tool. Final payload check pending. |
| `@tauri-apps/cli-linux-x64-gnu@2.12.4` | Apache-2.0 OR MIT | Tauri native installer build tool. Final payload check pending. |
| `@tauri-apps/cli-linux-x64-musl@2.12.4` | Apache-2.0 OR MIT | Tauri native installer build tool. Final payload check pending. |
| `@vue/devtools-api@6.6.4` | MIT | Upstream text restored. |
| `boolbase@1.0.0` | ISC | WebdriverIO test path. Final payload check pending. |
| `css-value@0.0.1` | MIT (README; no manifest declaration) | License or attribution preserved from package README. |
| `degenerator@5.0.1` | MIT | License or attribution preserved from package README. |
| `eastasianwidth@0.2.0` | MIT | Transitive string-width/glob tooling candidate. Final payload check pending. |
| `easy-table@1.2.0` | MIT | License or attribution preserved from package README. |
| `filelist@1.0.6` | Apache-2.0 | Upstream text restored. |
| `is-module@1.0.0` | MIT | License or attribution preserved from package README. |
| `is-reference@1.2.1` | MIT | Rollup build path. Final payload check pending. |
| `isarray@1.0.0` | MIT | License or attribution preserved from package README. |
| `jake@10.9.4` | Apache-2.0 | Upstream text restored. |
| `napi-wasm@1.1.0` | MIT | Watcher build/server path. Final payload check pending. |
| `sirv@3.0.2` | MIT | Upstream text restored. |
| `spdx-exceptions@2.5.0` | CC-BY-3.0 | License or attribution preserved from package README. |
| `spdx-license-ids@3.0.24` | CC0-1.0 | License or attribution preserved from package README. |
| `tr46@0.0.3` | MIT | Legacy whatwg-url tooling path. Final payload check pending. |
| `type-fest@3.13.1` | MIT OR CC0-1.0 | CC0 alternative recorded. |
| `type-fest@4.26.0` | MIT OR CC0-1.0 | CC0 alternative recorded. |

The 16 pending entries have no confirmed omission from a shipped payload. Examine the final generated client chunks/module graph and installer contents. If any pending entry is present in distributed code, recover its exact copyright and applicable license or NOTICE from upstream before shipping. Keep the same check for platform-specific entries in the Windows build inventory.

## Bundled components

| Component | Verified | Before distribution |
| --- | --- | --- |
| Taurilanzi | Original AGPL-3.0-only text and FS Tech Labs copyright are preserved. Both Tauri overlays and the Arch recipe install the license. | Provide the exact corresponding source from the download location. [AGPL §§1 and 6](../../LICENSE) |
| Rust and frontend | Target-filtered Cargo metadata and installed Bun packages supply the generated license inventory. This captures direct and transitive inputs, including tooling. | Compare against shipped native/static components and browser chunks. Record the source of redistributed Rust standard library/runtime components where applicable, along with the selected compiler version and host package origin. |
| Inter | The embedded renderer OFL and the separate `@fontsource-variable/inter@5.3.0` OFL and copyright are in the generated notice. | Check that the font and its notice reach each final bundle. Keep the OFL and applicable reserved-name terms with distributed fonts. |
| Node.js 24.22.1 | The cached Linux runtime retains the upstream aggregate LICENSE, including licenses for included components. Both build targets fetch hash-pinned distributions. | Verify the aggregate LICENSE in each installer. Retain the exact Node distribution and source references from the pinned release for any applicable component obligation. [Official release directory](https://nodejs.org/dist/v24.22.1/) |
| CPython 3.14.10 | The cached Linux tree and hash-verified Windows install-only archive contain CPython's license. The matching Linux and Windows full-archive manifests identify native licenses omitted from the install-only inventory. The generated notice now includes those upstream texts for each target. | Verify the final installer copies and supply applicable source. The Linux `_dbm` extension has a separate Berkeley DB source obligation. [Pinned source manifest](python/sources.json) · [Archive format](https://gregoryszorc.com/docs/python-build-standalone/main/distributions.html#install-only-archive) |
| pip and websockets | The cached Linux runtime tree and hash-verified Windows install-only archive retain pip 26.2.2's MIT text and vendor license files. The bundled websockets 16.0 wheel has the BSD-3-Clause text in its dist-info directory in the Linux runtime. Both targets unpack the same wheel. | Verify the notice files after packaging and after NSIS installation. |
| AppImage libraries and launcher | The historical R3 AppDir physically contains WebKitGTK/JavaScriptCore, GTK and related libraries. The historical extraction did not establish matching library notices or corresponding source. | Inventory every final bundled library, helper and AppImage runtime, mapping each to its precise source package, version, patches and applicable notices. Ship those notices and provide sources and any required library replacement or relinking provisions under the applicable licenses. Host-only dependencies in the native Arch recipe are separate from libraries bundled inside the AppImage. |

The Linux runtime's `_dbm` is retained by the packaging script. The full-archive manifest identifies its static `libdb.a` link and the upstream build pins Berkeley DB 6.0.19. Sleepycat §3 requires information on obtaining complete source for Berkeley DB and the accompanying software that uses it. The generated notice supplies exact CPython and Berkeley DB source URLs with checksums and the distribution build scripts and patches. Both source archives were downloaded and matched the pinned hashes. Retain the matching sources and build material with the public Linux distribution. Windows has no Berkeley DB entry in the audited manifest. [Sleepycat license](python/LICENSE.bdb.txt)

## Source and provenance release gate

The fork builder produces the exact project source tree used for the build, including license texts, the build and packaging scripts, lockfiles and recovered notices. It excludes `docs/maintenance/` and `HANDOFF.md`. The SHA-256 provenance record identifies the full commit, project source archive and matching installer. It is a local record of inputs and outputs. Compiler, host libraries and build tools can still differ across builders.

Before publishing binaries, assemble the per-artifact corresponding source and redistribution materials. Include any required dependency sources in their preferred form, exact native sources and downstream patches, build/install scripts, and documented source access and library-replacement provisions where applicable. For AGPL §6(d), make the corresponding source available at no further charge alongside the binary or provide clear directions next to it. An exact project archive with dependency lockfiles only records what the build started from. It does not supply all the necessary dependency sources. Confirm availability of any external exact-source links used to meet source obligations. Keep the matching archive, source materials and checksums together.

Inspect the final public archives and their file content for private paths, addresses, credentials, logs and maintainer identity before publishing. Use **pedrinhofps** as the public maintainer identity and preserve third-party and upstream credits. Transmit the reviewed archive separately from the private branch's Git history. The experimental CI artifact contains the installer, checksum and provenance record; attach its matching source and required materials before any public binary distribution.
