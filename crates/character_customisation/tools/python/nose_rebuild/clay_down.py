"""Clay renders of the nose: KOTOR's own mesh, our live head and the free fit, from the front, three quarters and below.

Usage: clay.py <obj folder> <out.png> <fit suffix> <head,head,...>
"""
import sys
import numpy as np
import moderngl
from PIL import Image, ImageDraw

SIZE = 360
HALF = 22.0
VIEWS = [("looking up the nose", 0, -30), ("looking up, from the side", 20, -25)]


def load(path):
    v, t = [], []
    for line in open(path):
        if line.startswith("v "):
            v.append([float(x) for x in line.split()[1:4]])
        elif line.startswith("f "):
            t.append([int(x) - 1 for x in line.split()[1:4]])
    v, t = np.array(v), np.array(t)
    # weld KOTOR's triangle soup so the normals are smooth
    key = np.round(v, 3)
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    v, t = v[first], inv.reshape(-1)[t]
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for c in range(3):
        np.add.at(n, t[:, c], fn)
    n /= np.linalg.norm(n, axis=1, keepdims=True) + 1e-12
    return v, t, n


def turn(yaw, pitch):
    a, b = np.radians(yaw), np.radians(pitch)
    ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    return rx @ ry


ctx = moderngl.create_standalone_context()
prog = ctx.program(
    vertex_shader="""
#version 330
uniform mat3 rot; uniform vec3 centre; uniform float half_size;
in vec3 pos; in vec3 nrm; out vec3 n;
void main() { vec3 p = rot * (pos - centre); n = rot * nrm; gl_Position = vec4(p.x / half_size, p.y / half_size, -p.z / 200.0, 1.0); }
""",
    fragment_shader="""
#version 330
in vec3 n; out vec4 colour;
void main() {
  vec3 m = normalize(n);
  float key = max(dot(m, normalize(vec3(0.6, 0.8, 0.9))), 0.0);
  float fill = max(dot(m, normalize(vec3(-0.8, 0.2, 0.6))), 0.0);
  vec3 c = vec3(0.80, 0.74, 0.68) * (0.18 + 0.72 * key + 0.25 * fill);
  colour = vec4(pow(c, vec3(1.0 / 1.1)), 1.0);
}
""",
)
fbo = ctx.simple_framebuffer((SIZE, SIZE))


def render(mesh, centre, yaw, pitch):
    v, t, n = mesh
    data = np.hstack([v, n]).astype("f4")
    vbo = ctx.buffer(data.tobytes())
    ibo = ctx.buffer(t.astype("i4").tobytes())
    vao = ctx.vertex_array(prog, [(vbo, "3f 3f", "pos", "nrm")], ibo)
    prog["rot"].write(turn(yaw, pitch).T.astype("f4").tobytes())
    prog["centre"].value = tuple(centre)
    prog["half_size"].value = HALF
    fbo.use()
    ctx.enable(moderngl.DEPTH_TEST)
    ctx.clear(0.12, 0.12, 0.13, depth=1.0)
    vao.render()
    img = Image.frombytes("RGB", (SIZE, SIZE), fbo.read(components=3)).transpose(Image.FLIP_TOP_BOTTOM)
    vao.release(), vbo.release(), ibo.release()
    return img


def main():
    folder, out, fit, heads = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4].split(",")
    kinds = [("KOTOR", "kotor"), ("Live", "live"), ("Base, two root sliders only", "base"), ("Now", "e10")]
    cols = len(VIEWS) * len(kinds)
    label = 22
    sheet = Image.new("RGB", (cols * SIZE, label + len(heads) * (SIZE + label)), (20, 20, 22))
    d = ImageDraw.Draw(sheet)
    for vi, (vname, _, _) in enumerate(VIEWS):
        for ki, (kname, _) in enumerate(kinds):
            d.text(((vi * len(kinds) + ki) * SIZE + 6, 4), f"{vname}, {kname}", fill=(230, 230, 230))
    for hi, h in enumerate(heads):
        meshes = [load(f"{folder}/{h}_{suffix}.obj") for _, suffix in kinds]
        live = meshes[1][0]
        near = live[(np.abs(live[:, 0]) < 10) & (live[:, 1] < -20) & (live[:, 1] > -70)]
        tip = near[np.argmax(near[:, 2])]
        centre = np.array([0.0, float(__import__("os").environ.get("CY", tip[1] + 12.0)), tip[2] - 12.0])
        y = label + hi * (SIZE + label)
        d.text((6, y + 2), h, fill=(255, 210, 120))
        for vi, (_, yaw, pitch) in enumerate(VIEWS):
            for ki, m in enumerate(meshes):
                sheet.paste(render(m, centre, yaw, pitch), ((vi * len(kinds) + ki) * SIZE, y + label))
    sheet.save(out)


main()
