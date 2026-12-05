"""Clay close-ups of the zone between the eyes' inner corners: KOTOR's skin subdivided twice (zone_kotor), then each build, from the
front and from three quarters above. One pair of rows per head.
python zone_clay.py <targets dir> <kotor_sub folder> <out.png> <head,head,...> name=dump.bin ..."""
import os, sys, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import moderngl
from PIL import Image, ImageDraw
from zonecommon import meta, kotor, skin_triangles, builds

SIZE, HALF = 300, 15.0
VIEWS = [("front", 0, 0), ("three quarters above", 35, 25)]


def smooth_mesh(P):
    v = P.reshape(-1, 3)
    _, first, inv = np.unique(np.round(v, 3), axis=0, return_index=True, return_inverse=True)
    v, t = v[first], inv.reshape(-1, 3)
    n = np.zeros_like(v)
    fn = np.cross(v[t[:, 1]] - v[t[:, 0]], v[t[:, 2]] - v[t[:, 0]])
    for c in range(3): np.add.at(n, t[:, c], fn)
    return v, t, n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


def turn(yaw, pitch):
    a, b = np.radians(yaw), np.radians(pitch)
    ry = np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
    rx = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]])
    return rx @ ry


ctx = moderngl.create_standalone_context()
prog = ctx.program(vertex_shader="""
#version 330
uniform mat3 rot; uniform vec3 centre; uniform float half_size;
in vec3 pos; in vec3 nrm; out vec3 n;
void main() { vec3 p = rot * (pos - centre); n = rot * nrm; gl_Position = vec4(p.x / half_size, p.y / half_size, -p.z / 200.0, 1.0); }
""", fragment_shader="""
#version 330
in vec3 n; out vec4 colour;
void main() {
  vec3 m = normalize(n);
  float key = max(dot(m, normalize(vec3(0.6, 0.8, 0.9))), 0.0);
  float fill = max(dot(m, normalize(vec3(-0.8, 0.2, 0.6))), 0.0);
  vec3 c = vec3(0.80, 0.74, 0.68) * (0.18 + 0.72 * key + 0.25 * fill);
  colour = vec4(pow(c, vec3(1.0 / 1.1)), 1.0);
}
""")
fbo = ctx.simple_framebuffer((SIZE, SIZE))


def render(mesh, yaw, pitch, centre):
    v, t, n = mesh
    vbo = ctx.buffer(np.hstack([v, n]).astype("f4").tobytes()); ibo = ctx.buffer(t.astype("i4").tobytes())
    vao = ctx.vertex_array(prog, [(vbo, "3f 3f", "pos", "nrm")], ibo)
    prog["rot"].write(turn(yaw, pitch).T.astype("f4").tobytes())
    prog["centre"].value = tuple(float(c) for c in centre); prog["half_size"].value = HALF
    fbo.use(); ctx.enable(moderngl.DEPTH_TEST); ctx.clear(0.12, 0.12, 0.13, depth=1.0); vao.render()
    img = Image.frombytes("RGB", (SIZE, SIZE), fbo.read(components=3)).transpose(Image.FLIP_TOP_BOTTOM)
    vao.release(); vbo.release(); ibo.release()
    return img


S, K, out, heads = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4].split(",")
m, *_ = meta(S)
B = builds(S, sys.argv[5:])
T, _, _ = skin_triangles(next(iter(B.values())).shape[1])
cols = ["kotor"] + list(B)
sheet = Image.new("RGB", ((SIZE + 6) * len(cols), (SIZE * 2 + 20) * len(heads) + 20), (20, 20, 20))
dr = ImageDraw.Draw(sheet)
for c, col in enumerate(cols): dr.text((c * (SIZE + 6) + 4, 4), col, fill=(255, 255, 255))
for r, h in enumerate(heads):
    i = m["heads"].index(h)
    meshes = [smooth_mesh(kotor(K, h))] + [smooth_mesh(B[b][i][T]) for b in B]
    v = meshes[0][0]
    near = v[(np.abs(v[:, 0]) < 1.5) & (np.abs(v[:, 1]) < 1.5)]
    centre = (0.0, 0.0, near[:, 2].max() - 4 if len(near) else 0.0)
    y0 = 20 + r * (SIZE * 2 + 20)
    dr.text((4, y0 + 4), h, fill=(255, 255, 0))
    for vi, (_, yaw, pitch) in enumerate(VIEWS):
        for c, mesh in enumerate(meshes):
            sheet.paste(render(mesh, yaw, pitch, centre), (c * (SIZE + 6), y0 + 18 + vi * SIZE))
sheet.save(out)
