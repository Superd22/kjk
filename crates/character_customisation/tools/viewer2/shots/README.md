# The warm shot server

`shots.mjs` keeps one headless Chrome open on viewer 2 and switches heads inside the page, so a picture does not wait for the page to
load again. The first load takes a few seconds. After that, a picture takes about half a second and a head switch about one second.
Chrome never opens a window.

## Start and stop

```
node shots.mjs serve [--port 8871] [--url <viewer 2 page>] [--size 1200x900] [--swiftshader]
node shots.mjs quit [--port 8871]
```

Start the server with the Bash tool's `run_in_background`, then wait until `node shots.mjs status` answers. It serves viewer 2 on port
8765 by default. A test page of a conversation is given with `--url`, for example `--url http://127.0.0.1:8841/viewer2/index.html?fit=zx5s3`.

The server runs Chrome on the GPU, as David's browser does, so the live paint shows. `--swiftshader` runs it without the GPU, and then the
page falls back to the newest baked paint.

Each server owns one Chrome profile folder, `$TMPDIR/kjk-shots-<port>`. It deletes that folder, and no other, when it quits or is
stopped. Two conversations can run two servers on two ports.

## Pictures

```
node shots.mjs shoot --out <dir> --heads pfha05,p_carthh --angles front,three,side --crops head,eyes,mouth,nose --sheet
node shots.mjs shoot request.json
```

A request names:

- `heads`: a list of head names, or `all` for the 57 heads.
- `angles`: `front`, `three` (35 degrees) and `side` (90 degrees). The default is `front`.
- `crops`: `head` (the whole head), `eyes`, `mouth` and `nose`. The default is `head`. A close-up from the side looks at the eye nearer
  the camera.
- `hair`: `none` (the default), `ours` or `kotor`.
- `layers`: `on` (the default) shows the lid pieces, the caruncles and the eye paint. `off` hides them, as the page's "Shape only" does.
- `paint`: `live` (the default on the GPU), `baked`, `none` (clay) or `kotor`.
- `compare`: `side` (the default) puts KOTOR's head on the left and ours on the right. `ours` and `original` show one head.
- `dist`: the camera's distance in metres per crop, for example `{"eyes": 0.12}`. The defaults are 0.6 for the head, 0.17 for the eyes
  and 0.2 for the mouth and the nose.
- `sheet`: also writes `sheet.png`, a contact sheet with one row per head and one column per crop and angle.
- `url`: another page to load first.

Each picture is `<out>/<head>_<crop>_<angle>.png`. It shows only the canvas, without the page's buttons. The answer lists the pictures,
the seconds taken and any head that failed to load, with the text of its red error panel.

## The smoke load

```
node shots.mjs smoke [--heads a,b]
```

It loads every head in the page, one after the other, and lists each head that shows the red error panel, with the panel's text. All
57 heads take about one minute. The offline check, `load_check` in head_readings, gives the same answer in under a second and should be
run first; the smoke load proves that the page itself loads.

## Page reads

```
node shots.mjs eval --head pfha05 --expr 'headViewer2.ours.sliderBalls' [--settle]
```

It switches to the head, waits for the live paint with `--settle`, evaluates the expression in the page and prints its value as JSON. It
replaces opening a new Chrome for a one-off reading of the page.
