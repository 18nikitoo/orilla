"""El fondo de Orilla: la mascota en la playa, de noche y de día, en 4K.
Uso: python pixeles.py <carpeta>   (la app usa recursos/orilla-*.png)"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

W, H, AUMENTO = 384, 216, 10
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - .47
y, x = np.mgrid[0:H, 0:W]
b = BAYER[y % 4, x % 4]
hexa = lambda c: np.array([int(c[i:i + 2], 16) for i in (1, 3, 5)], np.uint8)

def tramas(t, colores):
    n = np.clip(np.floor(np.clip(t, 0, 1) * (len(colores) - 1) + .5 + b * .95), 0, len(colores) - 1).astype(int)
    return np.array([hexa(c) for c in colores])[n]

NOCHE = dict(cielo=['#17110F', '#241613', '#3A1D16', '#5A2A1C', '#843D26', '#B25A39', '#D97F5B'], cerros='#4A2318',
             mar=['#A9512F', '#7E3A24', '#57281B', '#3A1C15'], brillo=('#B7623F', '#6E3322'), reflejo=('#F0B493', '#C97450'), espuma='#F2C9B4',
             arena=['#8A4A32', '#6B3523', '#47241A', '#2A1814'], sombra='#47241A')
DIA = dict(cielo=['#F6D3BE', '#F8DCCB', '#FAE5D8', '#FBEDE3', '#FDF4EC'], cerros='#E0A88C',
           mar=['#A9C2A8', '#97B396', '#86A586', '#7A9A7C'], brillo=('#D3E0CF', '#A8C0A5'), reflejo=('#FBE3D3', '#E9CDB8'), espuma='#FFFDF9',
           arena=['#F3D9C4', '#EFCFB6', '#E9C3A7', '#E1B697'], sombra='#D9A585')

def escena(p, noche):
    rng = np.random.default_rng(7)
    img = tramas((y / 128) ** 1.25, p['cielo'])
    ax, ay = 286, 52
    da = np.hypot(x - ax, y - ay)
    if noche:
        for _ in range(95):
            i, j = int(rng.integers(0, W)), int(rng.integers(0, 78))
            img[j, i] = hexa(rng.choice(['#F2C9B4', '#B9795D', '#7D4A38']))
        img[da < 17.5] = hexa('#F6D9C6')
        img[(da < 17.5) & (np.hypot(x - ax + 5, y - ay + 4) > 17)] = hexa('#E2B095')
        for i, j, r in ((280, 48, 2.6), (291, 58, 3.4), (292, 45, 1.7)):
            img[np.hypot(x - i, y - j) < r] = hexa('#E2B095')
    else:
        img[(da < 31) & (b * 22 + da < 27)] = hexa('#FBE0CF')
        img[da < 17.5] = hexa('#D97757')
        img[(da < 17.5) & (np.hypot(x - ax - 4, y - ay - 4) > 17.5)] = hexa('#EC9F80')
        for cx, cy, t in ((66, 34, 1.0), (168, 58, .7), (346, 82, .8), (226, 22, .55)):
            nube = np.zeros((H, W), bool)
            for dx, dy, r in ((-20, 3, 7), (-8, -3, 10), (6, -1, 9), (18, 3, 7)):
                nube |= np.hypot(x - cx - dx * t, (y - cy - dy * t) * 1.15) < r * t
            nube |= (np.abs(x - cx) < 27 * t) & (y >= cy + 3 * t) & (y < cy + 9 * t)
            nube &= y < cy + 9 * t
            img[nube] = hexa('#FFFDF9')
            img[nube & (y >= cy + 5 * t)] = hexa('#F6DCCB')
    lejos = 118 - (6 * np.sin(x / 27) + 4 * np.sin(x / 11 + 1)).astype(int)
    img[(y > lejos) & (y < 128)] = hexa(p['cerros'])
    mar = y >= 126
    img[mar] = tramas((y - 126) / 46, p['mar'])[mar]
    for j in range(128, 172, 2):  # reflejo del astro y brillos del agua
        for _ in range(3):
            i = int(ax + rng.normal(0, 5 + (j - 128) * .42))
            img[j, i:i + int(rng.integers(3, 10))] = hexa(p['reflejo'][j >= 150])
        i = int(rng.integers(0, W - 14))
        img[j, i:i + int(rng.integers(4, 13))] = hexa(p['brillo'][j >= 146])
    orilla = 170 + (5 * np.sin(x / 46 + 1.2) + 2 * np.sin(x / 17)).astype(int)
    img[(y >= orilla - 2) & (y < orilla)] = hexa(p['espuma'])
    arena = y >= orilla
    img[arena] = tramas((y - orilla) / 44, p['arena'])[arena]
    for i, j in ((26, 196), (30, 193), (196, 184), (322, 190), (352, 201), (214, 187)):  # conchitas y piedras
        img[j, i:i + 2] = hexa(p['espuma' if i % 4 else 'sombra'])
    personaje(img, p, noche)
    return img

def personaje(img, p, noche):
    mx, my = 70, 160
    def r(i, j, n, m, c):  # en píxeles de la mascota (2 por lado)
        img[my + int(j * 2):my + int((j + m) * 2), mx + int(i * 2):mx + int((i + n) * 2)] = hexa(c)
    img[my + 28:my + 31, mx + 2:mx + 56] = hexa(p['sombra'])
    if not noche:  # quitasol clavado detrás
        qx, qy = mx - 6, my - 10
        img[qy:my + 29, qx:qx + 2] = hexa('#B98A6C')
        d = np.hypot((x - qx - .5) / 1.35, y - qy - 2)
        copa = (d < 17) & (y < qy + 3 - (np.abs(((x - qx + 60) % 10) - 5) > 3))
        img[copa] = hexa('#FFFDF9')
        img[copa & (np.floor((x - qx - .5) / (1.35 * np.sqrt(np.maximum(1 - ((y - qy - 2) / 17) ** 2, .02)) * 17) * 3.5 + .5) % 2 == 0)] = hexa('#D97757')
    T, O, C = '#D97757', '#141413', '#F2C9B4'
    for q in ((4, 12, 1, 2), (6, 12, 1, 2), (9, 12, 1, 2), (11, 12, 1, 2), (1, 7, 2, 2), (13, 7, 2, 2), (4, 4, 8, 1), (3, 5, 10, 7)):
        r(*q, T)
    r(12, 5, 1, 7, '#F0A486')
    r(6, 6, 1, 2, O); r(11, 6, 1, 2, O); r(4, 9, 1, 1, C); r(12, 9, 1, 1, C)
    r(7, 2, 1, 2, '#6F8C6C'); r(8, 2, 1, 1, '#6F8C6C')
    for i, j in ((7, -1), (6, 0), (8, 0), (7, 1)):
        r(i, j, 1, 1, C if noche else '#FFFDF9')
    r(7, 0, 1, 1, '#C96442')
    # Notebook de lado: tapa inclinada, base y, de noche, la luz de la pantalla.
    if noche:
        t = (mx + 47 - x) / 17
        luz = (t > 0) & (t < 1) & (b + .47 > t * .95) & (np.abs(y - my - 19) < 6 + t * 3) & (y < my + 26)
        img[luz] = (img[luz] * .55 + hexa('#F6C9AC') * .45).astype(np.uint8)
    tapa, base = ('#A39A8F', '#CFC6BA') if noche else ('#6E675F', '#8F877D')
    for j in range(13):
        i = mx + 47 + j // 3
        img[my + 26 - j, i:i + 2] = hexa(tapa)
        img[my + 26 - j, i - 1] = hexa('#FFE9D6')
    img[my + 26:my + 28, mx + 33:mx + 49] = hexa(base)

if __name__ == '__main__':
    d = Path(sys.argv[1]); d.mkdir(parents=True, exist_ok=True)
    for nombre, colores, noche in (('orilla-noche', NOCHE, True), ('orilla-dia', DIA, False)):
        im = Image.fromarray(escena(colores, noche)).resize((W * AUMENTO, H * AUMENTO), Image.NEAREST)
        im.convert('P', palette=Image.ADAPTIVE, colors=256).save(d / f'{nombre}.png', optimize=True)
        im.resize((W, H), Image.NEAREST).save(d / f'{nombre}-chico.png', optimize=True)  # muestra de Configuración
