# Third-party licences

Kubushka itself is under the MIT licence: see [LICENSE](LICENSE).

The notebook has no dependencies. Its program is built from this repository
alone - no crate, no JavaScript library, no font, no picture from elsewhere.
But what is *built* from it contains the work of others, and so does the
launcher once it is packed. This file says what, and under which terms.

## In every notebook (`kubushka.html`)

### The Rust standard library

The compiled program (WebAssembly) contains parts of Rust's `core`, `alloc`
and `std`, and of the crates these are built from (among them `hashbrown`,
`dlmalloc`, `compiler_builtins` and `libm`).

- Licence: Apache-2.0 OR MIT. Kubushka uses it under the MIT licence, below.
- Copyright: The Rust Project Developers (see <https://thanks.rust-lang.org>)
- The complete list of what the standard library is made of comes with every
  Rust toolchain: `share/doc/rust/COPYRIGHT-library.html`, or
  <https://doc.rust-lang.org/stable/COPYRIGHT-library.html>.
- `compiler_builtins` contains code of the LLVM project (Apache-2.0 WITH
  LLVM-exception); the exception frees what a compiler embeds into a compiled
  program from the notice requirements of that licence.

```
Copyright (c) The Rust Project Developers

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

### Unicode data

The standard library's tables of what a character is (a letter, a digit, upper
or lower case) are made from the Unicode Character Database.

- Licence: Unicode-3.0
- Copyright: 1991-2024 Unicode, Inc.

```
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```

## In the launcher, once it is packed (`launcher/dist/`)

The launcher's own code needs nothing but Electron. An installer made by
`node dist.mjs` contains:

### Electron

- Licence: MIT
- <https://github.com/electron/electron>

```
Copyright (c) Electron contributors
Copyright (c) 2013-2020 GitHub Inc.

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

### Chromium, Node.js and what they are made of

Electron is Chromium and Node.js, and these consist of several hundred
components under licences of their own (BSD, MIT, Apache-2.0, LGPL for FFmpeg,
and others). Their notices are far too long for this file, and they travel with
the program: every installed launcher has `LICENSES.chromium.html` and
`LICENSE.electron.txt` beside it, and this file and Kubushka's own licence
among its resources.

### What packs it

- [electron-builder](https://github.com/electron-userland/electron-builder)
  (MIT) makes the installers.
- The Windows installer is made with
  [NSIS](https://nsis.sourceforge.io/License) (zlib/libpng licence; its
  compression modules under the bzip2 licence and the Common Public License
  1.0).
- The Linux `.AppImage` starts with the
  [AppImage runtime](https://github.com/AppImage/AppImageKit) (MIT).

## Used to build and to test, and not passed on

The Rust toolchain; Node.js, Chromium, Electron, Xvfb and Wine for the tests
and for packing. None of it is in this repository, and none of it is in a
notebook.
