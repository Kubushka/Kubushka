# The website of Kubushka

This branch is what <https://kubushka.github.io/Kubushka/> serves:

- `index.html` — the page, in one file, with nothing fetched from elsewhere
- `assets/` — the screenshots it shows
- `kubushka.html` — a built notebook, running in the page and offered for download
- `philosophy.html` — an example: a notebook about philosophy, built from the same program (`./build.sh --store … --attach … --out philosophy.html`); its pictures are from Wikimedia Commons and credited on its own sheets
- `history.html` — a second example: a notebook about human history, built the same way; its pictures too are from Wikimedia Commons and credited on its own sheets
- `mathematics.html` — a third example: a notebook about mathematics, built the same way; its pictures too are from Wikimedia Commons and credited on its own sheets
- `medicine.html` — a fourth example: a notebook about medicine, built the same way; its pictures too are from Wikimedia Commons and credited on its own sheets
- `electrical.html` — a fifth example: a notebook about electrical engineering, built the same way; its pictures too are from Wikimedia Commons and credited on its own sheets

The program lives on the branch [`main`](https://github.com/Kubushka/Kubushka).
To bring the notebook here up to date: run `./build.sh` on `main` and copy
`kubushka.html` over this one.
