# Third-party notices

COTW Rare Hunter is not affiliated with Avalanche Studios, Expansive Worlds or Valve. Game names identify compatible user-owned content. No original game models, textures or archives are included.

The SAVE/ADF reader follows the documented Waypoint grammar; Rust code is an adaptation/reimplementation with attribution retained. Species hashes and reserve names are sourced from Waypoint. Trophy and fur data and visual seed conversion are sourced from APC. Only read-only operations were reimplemented; population editing functions are not included.

Waypoint: https://github.com/hakkitoudouble/waypoint — MIT, copyright 2026 hakkitoudouble.
APC: https://github.com/RyMaxim/apc — MIT, copyright 2018-2019 Krzysztof Kamieniecki, 2024-2025 Ryan Maxim.
APC credits xpltive / 0xsthsth1337 for the visual fur algorithm: https://github.com/xpltive.
Community fur frequency bands were inspected in Waypoint's cotw/data/fur_catalogue.json. They are conventions, not official game classes.
The TAB v3 index grammar is adapted from DECA ff_arc_tab.py (MIT), copyright 2018-2019 Krzysztof Kamieniecki. No proprietary game resource is incorporated.

Rust dependencies include egui/eframe, windows-rs, serde/serde_json, notify, flate2, image, sha2, thiserror, rfd and rusqlite with bundled SQLite, plus their transitive build/runtime dependencies. Dependency licence files available in the local registry are collected under third-party-licenses/. Cargo.lock records exact resolved versions. Source dependencies and their Cargo.toml licence expressions remain available via crates.io.

The Direct3D 11 frontend uses hudhook 0.9.3 (MIT, Andrea Venuta), its bundled MinHook (BSD-style 2-clause licence, Tsuda Kageyu), imgui-rs/imgui-sys (MIT OR Apache-2.0) and bundled Dear ImGui (MIT, Omar Cornut and contributors). Their licence texts, including bundled vendor licences, are included under third-party-licenses/. The local Segoe UI font is read from the user's Windows installation and is not redistributed. The small Direct3D test host follows the documented Windows API patterns illustrated in hudhook's MIT-licensed test harness; no game code is included.

The MIT texts for the two adapted sources follow.


MIT License

Copyright (c) 2026 hakkitoudouble

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

MIT License

Copyright (c) 2018-2019 Krzysztof Kamieniecki
Copyright (c) 2024-2025 Ryan Maxim

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
MIT License

Copyright (c) 2018-2019 Krzysztof Kamieniecki

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

