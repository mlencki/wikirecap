# Fonts for pictures

The pictures that link previews show are drawn on the server, which needs TrueType files rather than the web fonts of the pages. These are static instances of the same two families, cut to Latin, Greek and Cyrillic.

- Source Serif 4 (titles) and Inter Tight (everything else), both under the SIL Open Font License (the `*-OFL.txt` files), from https://github.com/google/fonts/tree/main/ofl.
- Made with fontTools 4.60.1:

```sh
fonttools varLib.instancer 'SourceSerif4[opsz,wght].ttf' wght=600 opsz=60 -o serif.ttf
pyftsubset serif.ttf --unicodes='U+0000-024F,U+0259,U+02B0-02FF,U+0300-036F,U+0370-03FF,U+0400-04FF,U+1E00-1EFF,U+2000-206F,U+20AC,U+2116,U+2122' \
    --layout-features='kern,liga,locl' --output-file=source-serif-4-600.ttf
```

The other three files are made the same way, with `wght=400`, and from `InterTight[wght].ttf` without `opsz`.
