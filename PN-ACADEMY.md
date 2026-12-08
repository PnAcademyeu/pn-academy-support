# PN Academy Support

PN Academy Support is the remote-help app PN Academy teachers use to connect to a
student's computer during lessons. It is a modified build of
[RustDesk](https://github.com/rustdesk/rustdesk).

## License

- RustDesk is licensed under the GNU Affero General Public License v3.0 (see `LICENCE`).
  This modified version is distributed under the same license, and its complete source
  code is this repository.
- RustDesk is Copyright © Purslane Tech Pte. Ltd. and its contributors.

## Name and logo

The "PN Academy" name and the PN Academy logo are not covered by the AGPL license.
They identify PN ACADEMY s.r.o. and may not be used for builds made by others.
If you build this code yourself, replace the name and the icons first.

## What is changed from RustDesk

- `src/pn_branding.rs`: app name, preset PN Academy server, upstream update check off.
- Theme colors (`flutter/lib/common.dart`), icons, app names and bundle identifiers.
- `.github/workflows/pn-build.yml`: builds Windows, macOS and Android packages.
