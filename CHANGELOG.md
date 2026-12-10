# Changelog

## 0.1.0 (2026-12-10)


### Features

* add rechargeable batteries ([#25](https://github.com/bennymxckz/wireyard/issues/25)) ([8060e3e](https://github.com/bennymxckz/wireyard/commit/8060e3e62c5875a51b95cbdafd33eef2585cfe95))
* add switches, gates and the memory cell ([#24](https://github.com/bennymxckz/wireyard/issues/24)) ([204ffda](https://github.com/bennymxckz/wireyard/commit/204ffdaf181da940013fec2cc8d207f16386a77c))
* **app:** add the desktop editor shell ([#13](https://github.com/bennymxckz/wireyard/issues/13)) ([7cba1d3](https://github.com/bennymxckz/wireyard/commit/7cba1d3f24c0feae8510a126692b5ff7132b6dc6))
* **app:** delete parts and wires from a right-click menu ([#17](https://github.com/bennymxckz/wireyard/issues/17)) ([e03453b](https://github.com/bennymxckz/wireyard/commit/e03453be84f75569bd452d432112495ed4cf6eec))
* **app:** place and wire parts with a live simulation ([#15](https://github.com/bennymxckz/wireyard/issues/15)) ([d8bcaa7](https://github.com/bennymxckz/wireyard/commit/d8bcaa73465c7b69e5058d85e2c0053149172199))
* **app:** press buttons from the canvas ([#52](https://github.com/bennymxckz/wireyard/issues/52)) ([492eabe](https://github.com/bennymxckz/wireyard/commit/492eabe54fb7ef85ddabacc687ec52652e246c79))
* **app:** redesign nodes around the part icon ([#20](https://github.com/bennymxckz/wireyard/issues/20)) ([3fb220e](https://github.com/bennymxckz/wireyard/commit/3fb220e64c4b5de796ea6d2b70c88ba3540c138f))
* **app:** save and open circuits ([#22](https://github.com/bennymxckz/wireyard/issues/22)) ([11ba8ba](https://github.com/bennymxckz/wireyard/commit/11ba8baa1791f6b190b7e11d7d62c3dc1bf976d1))
* **app:** show the game's item icons for parts ([#19](https://github.com/bennymxckz/wireyard/issues/19)) ([25505ab](https://github.com/bennymxckz/wireyard/commit/25505ab92131a339702814b78fce57f2e18ae843))
* **app:** undo and redo edits ([#23](https://github.com/bennymxckz/wireyard/issues/23)) ([2aa7b1b](https://github.com/bennymxckz/wireyard/commit/2aa7b1bb32f2c1f32c065e864bfbee981cc3ee6f))
* **core:** add smart switch and door controller ([#49](https://github.com/bennymxckz/wireyard/issues/49)) ([75beb54](https://github.com/bennymxckz/wireyard/commit/75beb54605b9265cd996c7220df6883a012fb5fa))
* **core:** add the batteries' fully charged output ([#60](https://github.com/bennymxckz/wireyard/issues/60)) ([7be53c6](https://github.com/bennymxckz/wireyard/commit/7be53c6eb4ff9290b091063328b3be63a9d750e8))
* **core:** add the button ([#51](https://github.com/bennymxckz/wireyard/issues/51)) ([c906069](https://github.com/bennymxckz/wireyard/commit/c906069aa92dac52e54967b35c2e7553d68eca21))
* **core:** add the circuit model ([#8](https://github.com/bennymxckz/wireyard/issues/8)) ([cb5fdba](https://github.com/bennymxckz/wireyard/commit/cb5fdbae34f5017df02b4ff9ae86dab8800f665d))
* **core:** cut short loops and bad root combiner inputs ([#12](https://github.com/bennymxckz/wireyard/issues/12)) ([7f7a5d5](https://github.com/bennymxckz/wireyard/commit/7f7a5d5e8c8241fd65db14e863183fb42da5d050))
* **core:** read and write .wyc circuit files ([#21](https://github.com/bennymxckz/wireyard/issues/21)) ([cb1f1df](https://github.com/bennymxckz/wireyard/commit/cb1f1dfd624858e1e8629c8d810a838919b7d762))
* **core:** simulate sources, distribution and consumers ([#11](https://github.com/bennymxckz/wireyard/issues/11)) ([724ea31](https://github.com/bennymxckz/wireyard/commit/724ea31a288c696b7688988365437896f4ff8922))
* **rules:** add the vanilla part catalog ([#6](https://github.com/bennymxckz/wireyard/issues/6)) ([dd8b1c5](https://github.com/bennymxckz/wireyard/commit/dd8b1c5d0eab804ebddf6ae39f01693f02c82961))


### Bug fixes

* **app:** match the dialog plugin's npm and crate versions ([#26](https://github.com/bennymxckz/wireyard/issues/26)) ([9a5ab12](https://github.com/bennymxckz/wireyard/commit/9a5ab12dc9fa6eca69750fe3ce01d7356ae3d34b))
* **app:** place dragged parts where they're dropped ([#16](https://github.com/bennymxckz/wireyard/issues/16)) ([c46b914](https://github.com/bennymxckz/wireyard/commit/c46b9143c23c2cc3308fe6b7930534389cbddd52))
* **core:** keep a memory cell set while set has power ([#57](https://github.com/bennymxckz/wireyard/issues/57)) ([8bd8696](https://github.com/bennymxckz/wireyard/commit/8bd86961cf173c99339e885eac3ec73e4d8631ca))
* **core:** let a full battery in use draw from the one feeding it ([#59](https://github.com/bennymxckz/wireyard/issues/59)) ([e9ee1fe](https://github.com/bennymxckz/wireyard/commit/e9ee1fe3cb3a8af46130c9860b8dee865c1ecf3f))
* **core:** limit root combiner inputs to 15 parts upstream ([#58](https://github.com/bennymxckz/wireyard/issues/58)) ([8e29f44](https://github.com/bennymxckz/wireyard/commit/8e29f444f47567fa0f7f5eab609be17d03d7e846))
* **core:** match the game's per-part update timing ([#54](https://github.com/bennymxckz/wireyard/issues/54)) ([fb3ad75](https://github.com/bennymxckz/wireyard/commit/fb3ad75a4e4503693deee4bff1b91c1a73fec2c3))
* **core:** take a branch's amount even when its branch output is unwired ([#53](https://github.com/bennymxckz/wireyard/issues/53)) ([4701e15](https://github.com/bennymxckz/wireyard/commit/4701e15575041ef6edb9ff15294c4a8b3d4cfad8))
* keep power on unchanged parts when the circuit is edited ([#18](https://github.com/bennymxckz/wireyard/issues/18)) ([4647132](https://github.com/bennymxckz/wireyard/commit/4647132a61788d3b139f77c9bacee36e8407145e))
* **rules:** match the pump and fluid switch ports to the game ([#56](https://github.com/bennymxckz/wireyard/issues/56)) ([c7d9e07](https://github.com/bennymxckz/wireyard/commit/c7d9e07abc08ab9fbd9c048de3fb3bd3e471f67a))


### Performance

* add engine benchmarks on 10,000-part circuits ([#30](https://github.com/bennymxckz/wireyard/issues/30)) ([6a694d1](https://github.com/bennymxckz/wireyard/commit/6a694d1c5a11e838b2c12b37c5db92553e82178e))
