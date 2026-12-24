"""Fondos de pantalla de Orilla. Uso: python dibujar.py <carpeta> [ancho] [alto]"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

rng = np.random.default_rng(7)
hexa = lambda h: (np.array([int(h[i:i + 2], 16) for i in (1, 3, 5)]) / 255) ** 2.2
suave = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
mezcla = lambda a, b, t: a + (b - a) * t[..., None]

def rampa(x, paradas):
    xs = [p for p, _ in paradas]; cs = np.array([hexa(c) for _, c in paradas])
    return np.stack([np.interp(x, xs, cs[:, k]) for k in range(3)], -1)

def guardar(img, ruta):  # ruido de medio nivel: sin franjas en los degradados
    v = np.clip(img, 0, 1) ** (1 / 2.2) * 255
    Image.fromarray(np.clip(v + rng.triangular(-1, 0, 1, v.shape[:2])[..., None], 0, 255).round().astype(np.uint8)).save(ruta)

def malla(w, h):  # y: 0 arriba, 1 abajo. x: misma escala, 0 a la izquierda.
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    return (x + .5) / h, (y + .5) / h, w / h, 1 / h

def atardecer(w, h):
    x, y, a, px = malla(w, h)
    img = rampa(y, [(0, '#1D1412'), (.2, '#43201A'), (.4, '#93442B'), (.52, '#DB7F59'), (.62, '#EF9C74')])
    cx, cy, r = a * .64, .53, .125
    d = np.hypot(x - cx, y - cy)
    img += np.exp(-np.maximum(d - r, 0) * 5.5)[..., None] * hexa('#E8875F') * .55
    img = mezcla(img, rampa((y - cy + r) / (2 * r), [(0, '#FFE9D6'), (1, '#F6A67F')]), 1 - suave(r - px, r + px, d))
    capas = [(.600, .012, 1.3, .4, '#D9774F', '#B4532F'), (.665, .026, .95, 2.1, '#B9552F', '#8A3A20'), (.745, .034, .8, 4.0, '#8E3D22', '#5D2716'),
             (.830, .036, .7, 5.6, '#5F2A19', '#371A12'), (.915, .030, .62, .9, '#361B13', '#1B1210')]
    for base, amp, f, fase, claro, oscuro in capas:
        borde = base + amp * np.sin(x * f * np.pi + fase) + amp * .45 * np.sin(x * f * 2.3 * np.pi + fase * 2.7)
        sobre = borde - y
        img *= (1 - (.10 if base == .6 else .36) * np.exp(-np.maximum(sobre, 0) / .022) * (sobre > 0))[..., None]
        t = (y - borde) / .13
        cuerpo = rampa(t, [(0, claro), (1, oscuro)])
        cuerpo += (np.exp(-np.maximum(y - borde, 0) / .006) * np.exp(-((x - cx) / .75) ** 2))[..., None] * hexa(claro) * 1.3
        img = mezcla(img, cuerpo, suave(-px, px, y - borde))
    return img

def seda(w, h):
    x, y, a, px = malla(w, h)
    img = rampa(y * .6 + x / a * .4, [(0, '#1A1614'), (1, '#120F0E')])
    u = (x - a * .5) * .82 + (y - .5) * .57; v = -(x - a * .5) * .57 + (y - .5) * .82
    for k in range(5):  # cintas de vidrio, de atrás hacia adelante
        centro = .05 * k - .02 + .17 * np.sin(u * 2.1 + k * .55 + .4) + .06 * np.sin(u * 4.3 - k * .8)
        ancho = .17 + .05 * np.sin(u * 1.7 + k * 1.3)
        s = (v - centro) / ancho
        dentro = suave(1 + px / .17, 1 - px / .17, np.abs(s))
        luz = .5 + .5 * np.sin(s * 2.0 + u * 2.6 + k * .9)
        c = rampa(luz, [(0, '#2A1510'), (.35, '#7E3620'), (.7, '#D4704A'), (1, '#F6BE9E')])
        filo = np.exp(-np.maximum(1 - np.abs(s), 0) / .035) * (s < 0) * (.25 + .75 * luz)
        c = c + filo[..., None] * hexa('#FFC3A0') * .6
        visible = suave(-.72, .15, u) * (.70 + .06 * k)
        img *= (1 - .45 * visible * np.exp(-np.maximum(np.abs(s) - 1, 0) / .10) * (np.abs(s) > 1))[..., None]
        img = mezcla(img, c, dentro * visible)
    return img

def caja(x, y, cx, cy, mx, my, r):  # distancia a un rectángulo redondeado
    qx, qy = np.abs(x - cx) - mx + r, np.abs(y - cy) - my + r
    return np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r

def mirona(w, h):
    x, y, a, px = malla(w, h)
    img = rampa(y, [(0, '#2B211D'), (1, '#171311')])
    # La isla del ícono, enorme, asomada por el borde derecho.
    izq, cy, medio, r, f = a - .62, .56, .27, .25, .11
    d = caja(x, y, izq + 1, cy, 1, medio, r)
    for s in (-1, 1):  # curvas hacia afuera donde se une al borde
        ex, ey = a - f, cy + s * (medio + f)
        esquina = (x > ex) & (s * (y - cy) > medio - .001) & (s * (y - ey) < 0)
        d = np.where(esquina, np.minimum(d, f - np.hypot(x - ex, y - ey)), d)
        d = np.where(s * (y - ey) >= 0, np.minimum(d, np.hypot(x - a, y - ey)), d)
    img += np.exp(-np.maximum(d, 0) / .17)[..., None] * hexa('#C96442') * .16
    cuerpo = rampa((y - cy + medio) / (2 * medio) * .7 + (x - izq) / .62 * .3, [(0, '#EC9F80'), (.45, '#D97757'), (1, '#AF4D2C')])
    cuerpo += (np.exp(-np.abs(d + .004) / .0035) * suave(.2, -.3, (y - cy) / medio) * suave(a - f, a - f - .12, x))[..., None] * hexa('#FFD9C4') * .5
    img = mezcla(img, cuerpo, suave(px, -px, d))
    for ox in (.17, .33):
        o = caja(x, y, izq + ox, cy - .01, .034, .075, .034)
        img = mezcla(img, np.broadcast_to(hexa('#1A1513'), img.shape), suave(px, -px, o))
    return img

def pixeles(w, h):
    W, H = 384, 216
    bayer = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - .47
    y, x = np.mgrid[0:H, 0:W]; b = bayer[y % 4, x % 4]
    def tramas(t, colores): return np.array([hexa(c) for c in colores])[np.clip(np.floor(t * (len(colores) - 1) + .5 + b * .95), 0, len(colores) - 1).astype(int)]
    img = tramas(np.clip(y / 128, 0, 1) ** 1.25, ['#17110F', '#241613', '#3A1D16', '#5A2A1C', '#843D26', '#B25A39', '#D97F5B'])
    for _ in range(95):
        i, j = int(rng.integers(0, W)), int(rng.integers(0, 78)); img[j, i] = hexa(rng.choice(['#F2C9B4', '#B9795D', '#7D4A38']))
    lx, ly = 286, 52; dl = np.hypot(x - lx, y - ly)
    img[dl < 17.5] = hexa('#F6D9C6'); img[(dl < 17.5) & (np.hypot(x - lx + 5, y - ly + 4) > 17)] = hexa('#E2B095')
    for i, j, r in ((280, 48, 2.6), (291, 58, 3.4), (292, 45, 1.7)): img[np.hypot(x - i, y - j) < r] = hexa('#E2B095')
    lejos = 118 - (6 * np.sin(x / 27) + 4 * np.sin(x / 11 + 1)).astype(int); img[(y > lejos) & (y < 128)] = hexa('#4A2318')
    mar = y >= 126; img[mar] = tramas(np.clip((y - 126) / 46, 0, 1), ['#A9512F', '#7E3A24', '#57281B', '#3A1C15'])[mar]
    for j in range(128, 172, 2):  # reflejo de la luna y brillos
        k = 5 + (j - 128) * .42
        for _ in range(3): i = int(lx + rng.normal(0, k)); img[j, i:i + int(rng.integers(3, 10))] = hexa('#F0B493' if j < 150 else '#C97450')
        i = int(rng.integers(0, W - 14)); img[j, i:i + int(rng.integers(4, 13))] = hexa('#B7623F' if j < 146 else '#6E3322')
    orilla = 170 + (5 * np.sin(x / 46 + 1.2) + 2 * np.sin(x / 17)).astype(int)
    img[(y >= orilla - 2) & (y < orilla)] = hexa('#F2C9B4')
    arena = y >= orilla; img[arena] = tramas(np.clip((y - orilla) / 44, 0, 1), ['#8A4A32', '#6B3523', '#47241A', '#2A1814'])[arena]
    # La mascota en la arena, con su notebook
    mx, my, e = 70, 160, 2
    def p(i, j, n, m, c): img[my + int(j * e):my + int((j + m) * e), mx + int(i * e):mx + int((i + n) * e)] = hexa(c)
    img[my + 28:my + 31, mx + 2:mx + 62] = hexa('#47241A')
    T, O, C = '#D97757', '#141413', '#F2C9B4'
    for q in ((4, 12, 1, 2), (6, 12, 1, 2), (9, 12, 1, 2), (11, 12, 1, 2), (1, 7, 2, 2), (13, 7, 2, 2), (4, 4, 8, 1), (3, 5, 10, 7)): p(*q, T)
    p(12, 5, 1, 7, '#F0A486'); p(6, 6, 1, 2, O); p(11, 6, 1, 2, O); p(4, 9, 1, 1, C); p(12, 9, 1, 1, C)
    p(7, 2, 1, 2, '#8BA888'); p(8, 2, 1, 1, '#8BA888')
    for q in ((7, -1), (6, 0), (8, 0), (7, 1)): p(*q, 1, 1, C)
    p(7, 0, 1, 1, '#C96442')
    # Notebook de lado: base, tapa inclinada y la luz de la pantalla.
    for j in range(13):
        i0 = mx + 47 + j // 3; img[my + 26 - j, i0:i0 + 2] = hexa('#A39A8F'); img[my + 26 - j, i0 - 1] = hexa('#FFE9D6')
    img[my + 26:my + 28, mx + 33:mx + 49] = hexa('#CFC6BA')
    luz = (np.hypot((x - mx - 44) / 1.5, y - my - 20) + b * 7 < 11) & (x < mx + 46) & (y < my + 26)
    img[luz] = img[luz] * .72 + hexa('#FFD9BD') * .2
    n = max(1, round(h / H)); g = np.kron(img, np.ones((n, n, 1))); f0, c0 = max(0, (g.shape[0] - h) // 2), max(0, (g.shape[1] - w) // 2)
    return g[f0:f0 + h, c0:c0 + w]

if __name__ == '__main__':
    d = Path(sys.argv[1]); w, h = (int(v) for v in (sys.argv[2:4] or (1920, 1080)))
    for n, f in (('1-atardecer', atardecer), ('2-seda', seda), ('3-la-isla-que-mira', mirona), ('4-noche-de-pixeles', pixeles)):
        guardar(f(w, h), d / f'{n}.png'); print(n)
