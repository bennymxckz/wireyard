<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset=".github/images/header-dark-still.webp">
  <source media="(prefers-reduced-motion: reduce)" srcset=".github/images/header-light-still.webp">
  <source media="(prefers-color-scheme: dark)" srcset=".github/images/header-dark.webp">
  <img alt="Wireyard: plan, test and fix circuits before you build them" src=".github/images/header-light.webp">
</picture>

Build a circuit, watch where every rW goes, and find out whether it works before you build it in
game. Wireyard follows the current rules of [Rust](https://rust.facepunch.com/), tick by tick.

[Open in your browser](https://bennymxckz.github.io/wireyard/) · [Download](#download) ·
[User guide](book/src/introduction.md) · [Roadmap](ROADMAP.md) ·
[Discussions](https://github.com/bennymxckz/wireyard/discussions)

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset=".github/images/demo-dark-still.webp">
  <source media="(prefers-reduced-motion: reduce)" srcset=".github/images/demo-light-still.webp">
  <source media="(prefers-color-scheme: dark)" srcset=".github/images/demo-dark.webp">
  <img alt="Wiring a solar panel, a battery, an auto turret and a siren light together, then spotting a target to set off the siren" src=".github/images/demo-light.webp">
</picture>

## Download

| Windows | macOS | Linux |
| --- | --- | --- |
| [Installer (.exe)][exe] or [.msi][msi] | [.dmg][dmg] for Apple silicon and Intel | [.AppImage][appimage], [.deb][deb] or [.rpm][rpm] |

The builds aren't signed yet, so Windows and macOS warn you the first time you open one.

<!-- %2D because release-please would take "-1" for part of the version. -->
<!-- x-release-please-start-version -->
[exe]: https://github.com/bennymxckz/wireyard/releases/latest/download/Wireyard_0.4.1_x64-setup.exe
[msi]: https://github.com/bennymxckz/wireyard/releases/latest/download/Wireyard_0.4.1_x64_en-US.msi
[dmg]: https://github.com/bennymxckz/wireyard/releases/latest/download/Wireyard_0.4.1_universal.dmg
[appimage]: https://github.com/bennymxckz/wireyard/releases/latest/download/Wireyard_0.4.1_amd64.AppImage
[deb]: https://github.com/bennymxckz/wireyard/releases/latest/download/Wireyard_0.4.1_amd64.deb
[rpm]: https://github.com/bennymxckz/wireyard/releases/latest/download/Wireyard-0.4.1%2D1.x86_64.rpm
<!-- x-release-please-end -->

## What it does

<table>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset=".github/images/power-dark-still.webp">
        <source media="(prefers-reduced-motion: reduce)" srcset=".github/images/power-light-still.webp">
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/power-dark.webp">
        <img alt="A branch feeding a turret and a switch, with the power on each wire" src=".github/images/power-light.webp">
      </picture>
      <br><b>Watch the power</b><br>
      Every wire shows its rW live. Flip switches, set off sensors and run batteries down to see
      what happens.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/checks-dark.webp">
        <img alt="Two checks, turret on and bat charging, both passing" src=".github/images/checks-light.webp">
      </picture>
      <br><b>Check it works</b><br>
      Write down what should be true, like <code>turret on</code>, and see whether it still holds
      after every change.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/parts-dark.webp">
        <img alt="Icons of 28 parts" src=".github/images/parts-light.webp">
      </picture>
      <br><b>Use the parts you know</b><br>
      88 parts, from solar panels to SAM sites, each with a note on where its numbers come from.
    </td>
    <td width="50%" valign="top">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset=".github/images/mcp-dark.webp">
        <img alt="The MCP page in the settings" src=".github/images/mcp-light.webp">
      </picture>
      <br><b>Connect it over MCP</b><br>
      Claude and other MCP clients can design and test circuits, or edit the one you have open.
      <a href="book/src/mcp.md">Set it up</a>
    </td>
  </tr>
</table>

## Roadmap

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/roadmap-dark.svg">
  <img alt="Wireyard roadmap" src=".github/roadmap-light.svg">
</picture>

What each release covers: [ROADMAP.md](ROADMAP.md).

## If the game disagrees

The rules come from Facepunch's patch notes, community references and tests on a real server. If a
part behaves differently in game, please
[report the mismatch](https://github.com/bennymxckz/wireyard/issues/new?template=rule_mismatch.yml).

## Contributing

Bug reports and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) covers building from
source and the project layout.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Unless you explicitly state
otherwise, any contribution intentionally submitted for inclusion in Wireyard by you, as defined in
the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

The item icons are © Facepunch Studios and aren't covered by either; see the
[notice](app/public/parts/NOTICE.md). Wireyard is a fan project and isn't affiliated with or
endorsed by Facepunch Studios.
