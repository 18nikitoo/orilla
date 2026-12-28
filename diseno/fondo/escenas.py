"""Los fondos de los otros aspectos: la misma orilla y la misma mascota, en otros lugares.
Uso: python escenas.py <carpeta>   (la app usa recursos/<aspecto>-*.png)"""
import sys, numpy as np
from pathlib import Path
from PIL import Image
from pixeles import AUMENTO, W, H, x, y, b, hexa, tramas, personaje

def orilla_de(a=5, c=2): return 170 + (a * np.sin(x / 46 + 1.2) + c * np.sin(x / 17)).astype(int)
def mezcla(img, m, c, k): img[m] = (img[m] * (1 - k) + hexa(c) * k).astype(np.uint8)

def base(p, noche, fondo=None, semilla=7, estrellas=95, astro=(286, 52, 17.5), nubes=True):
    rng = np.random.default_rng(semilla)
    img = tramas((y / 128) ** 1.25, p['cielo'])
    ax, ay, ar = astro
    da = np.hypot(x - ax, y - ay)
    if noche:
        for _ in range(estrellas):
            i, j = int(rng.integers(0, W)), int(rng.integers(0, 84)); img[j, i] = hexa(rng.choice(p['estrellas']))
    if p.get('antes'): p['antes'](img, rng)
    luna, crater = p['astro']
    if ar:
        if not noche: img[(da < ar * 1.8) & (b * 22 + da < ar * 1.55)] = hexa(p['halo'])
        img[da < ar] = hexa(luna)
        img[(da < ar) & (np.hypot(x - ax + (5 if noche else -4), y - ay + (4 if noche else -4)) > ar - .5)] = hexa(crater)
        if noche:
            for i, j, r in ((-6, -4, 2.6), (5, 6, 3.4), (6, -7, 1.7)): img[np.hypot(x - ax - i, y - ay - j) < r] = hexa(crater)
    if not noche and nubes:
        for cx, cy, t in ((66, 34, 1.0), (168, 58, .7), (346, 82, .8), (226, 22, .55)):
            n = np.zeros((H, W), bool)
            for dx, dy, r in ((-20, 3, 7), (-8, -3, 10), (6, -1, 9), (18, 3, 7)): n |= np.hypot(x - cx - dx * t, (y - cy - dy * t) * 1.15) < r * t
            n |= (np.abs(x - cx) < 27 * t) & (y >= cy + 3 * t) & (y < cy + 9 * t); n &= y < cy + 9 * t
            img[n] = hexa(p['nube'][0]); img[n & (y >= cy + 5 * t)] = hexa(p['nube'][1])
    if fondo: fondo(img, p, rng)
    mar = y >= 126
    img[mar] = tramas((y - 126) / 46, p['mar'])[mar]
    for j in range(128, 172, 2):
        if ar:
            for _ in range(3):
                i = int(np.clip(ax + rng.normal(0, 5 + (j - 128) * .42), 0, W - 12)); img[j, i:i + int(rng.integers(3, 10))] = hexa(p['reflejo'][j >= 150])
        i = int(rng.integers(0, W - 14)); img[j, i:i + int(rng.integers(4, 13))] = hexa(p['brillo'][j >= 146])
    if p.get('agua'): p['agua'](img, rng)
    o = orilla_de()
    img[(y >= o - 2) & (y < o)] = hexa(p['espuma'])
    ar_ = y >= o
    img[ar_] = tramas((y - o) / 44, p['arena'])[ar_]
    for i, j in ((26, 196), (30, 193), (196, 184), (322, 190), (352, 201), (214, 187)): img[j, i:i + 2] = hexa(p['espuma' if i % 4 else 'sombra'])
    personaje(img, p, noche)
    if p.get('despues'): p['despues'](img, rng, noche)
    return img

def cerros(img, c, alto, a, l1, l2, f=0):
    s = alto - (a * np.sin(x / l1 + f) + a * .6 * np.sin(x / l2 + 1 + f)).astype(int); img[(y > s) & (y < 128)] = hexa(c)

def pino(img, cx, base_, h, c, luz=None):
    dy = y - (base_ - h)
    paso = h / 4
    ancho = ((dy % paso) / paso * .5 + dy / h) * h * .24
    m = (dy >= 0) & (y < base_ - 2) & (np.abs(x - cx) <= ancho)
    img[m] = hexa(c); img[(y >= base_ - 2) & (y <= base_) & (np.abs(x - cx) < 1.2)] = hexa(c)
    if luz: img[m & (x - cx > ancho * .45)] = hexa(luz)

# --- Bosque ---
def bosque(noche):
    def f(img, p, rng):
        cerros(img, p['cerros'][0], 104, 9, 34, 13)
        for i in range(0, W, 7): pino(img, i + int(rng.integers(-2, 3)), 127, int(rng.integers(15, 27)), p['cerros'][1])
        for i in range(-4, W, 11):
            if not 235 < i < 335: pino(img, i + int(rng.integers(-3, 4)), 128, int(rng.integers(26, 44)), p['cerros'][2], p['cerros'][3])
    def d(img, rng, noche):
        for cx, h in ((372, 96), (346, 70), (6, 78)): pino(img, cx, 196 if cx > 9 else 188, h, p_['cerros'][2], p_['cerros'][3])
        if noche:
            for _ in range(26):
                i, j = int(rng.integers(130, 380)), int(rng.integers(118, 200)); img[j, i:i + 2] = hexa('#F3E9A0'); mezcla(img, np.hypot(x - i - .5, y - j) < 2.6, '#F3E9A0', .28)
    p_ = dict(cielo=['#0C1512', '#12211B', '#1A3128', '#264638', '#3A6350', '#5C8A70', '#8DB394'], estrellas=['#DCE8D2', '#8FAE98', '#4F7060'], astro=('#EDF2DC', '#C6D3B4'), cerros=['#2C5040', '#1D382D', '#122620', '#1D3A2F'],
              mar=['#4F7D66', '#33594A', '#213E34', '#162B25'], brillo=('#6C9C82', '#2F5446'), reflejo=('#DDE9C8', '#8FB596'), espuma='#CFE0C4', arena=['#4A5D42', '#36482F', '#273624', '#1A251A'], sombra='#1C291C') if noche else \
         dict(cielo=['#CFE3D2', '#DAEADB', '#E6F1E4', '#F0F6EA', '#F8FAF1'], halo='#FBF3D6', astro=('#EFC46A', '#F7DC98'), nube=('#FFFFFF', '#DCEADD'), cerros=['#B5CFB4', '#8FB391', '#5F8A68', '#7BA47F'],
              mar=['#A8CFC0', '#8CBBAA', '#76A797', '#669687'], brillo=('#D8EDE2', '#A5CDBD'), reflejo=('#FBF0CC', '#DCE6BE'), espuma='#FFFFFA', arena=['#D9DDB4', '#CBD19F', '#B9C28B', '#A6B27A'], sombra='#93A06B')
    p_['despues'] = d
    return base(p_, noche, f, 11)

# --- Aurora ---
def aurora(noche):
    def velo(img, rng):
        if not noche: return
        for cy, c, amp, f, k in ((50, '#6FE0B8', 15, 0, .62), (34, '#9C8FD9', 12, 1.7, .6), (68, '#5FB8C9', 10, 3.1, .42)):
            s = cy + amp * np.sin(x / 41 + f) + 5 * np.sin(x / 15 + f * 2)
            t = (s - y) / (27 + 9 * np.sin(x / 9 + f))
            fuerza = np.where(y > s, np.clip(1 - (y - s) / 4, 0, 1), np.clip(1 - t, 0, 1)) * (.86 + .14 * np.sin(x / 5 + f))
            mezcla(img, fuerza + b * .55 > .52, c, k * .55); mezcla(img, fuerza + b * .55 > .84, c, k)
    def f(img, p, rng):
        for cx, h, an in ((40, 62, 1.15), (118, 44, 1.3), (205, 70, 1.05), (300, 50, 1.25), (372, 66, 1.1)):
            d = np.abs(x - cx) / an + 2.4 * np.sin(x / 3.1) ; pico = 128 - h + d
            m = (y > pico) & (y < 128); img[m] = hexa(p['cerros'][0]); img[m & (x > cx + 1)] = hexa(p['cerros'][1])
            nieve = m & (y < 128 - h * .58 + 4 * np.sin(x / 2.3)); img[nieve] = hexa(p['cerros'][2]); img[nieve & (x > cx + 1)] = hexa(p['cerros'][3])
    def d(img, rng, noche):
        for _ in range(70):
            i, j = int(rng.integers(0, W)), int(rng.integers(20, 210)); img[j, i] = hexa('#FFFFFF' if not noche else '#D9D6F2')
    p = dict(cielo=['#0D0B1E', '#14112B', '#1E1A40', '#2B2558', '#3D3473', '#574B91', '#7A6DB0'], estrellas=['#F1EEFF', '#A79FDB', '#5F568F'], astro=('#ECE9FB', '#C3BCE6'), cerros=['#2A2552', '#1D1940', '#CFCBEF', '#9790CC'],
             mar=['#4A4388', '#353069', '#25214D', '#191636'], brillo=('#6A8FB5', '#3E4A85'), reflejo=('#E4E0FB', '#8FC9C4'), espuma='#EFEDFC', arena=['#A9A4D3', '#8780BA', '#655E9A', '#474177'], sombra='#4E4783') if noche else \
        dict(cielo=['#D6D2F2', '#E1DDF6', '#EBE8F9', '#F4F1FB', '#FBF9FD'], halo='#FFF3E6', astro=('#F3B48C', '#F9D2B8'), nube=('#FFFFFF', '#E4E0F5'), cerros=['#B3AEDD', '#9A94CC', '#FFFFFF', '#E3E0F6'],
             mar=['#BCD3EA', '#A3BEDF', '#8FACD3', '#7F9CC6'], brillo=('#E6F1FA', '#BBD0EA'), reflejo=('#FFE9DA', '#E3D7E9'), espuma='#FFFFFF', arena=['#F7F6FD', '#ECEAF8', '#DEDBF1', '#CFCBE8'], sombra='#BDB8DD')
    p['antes'] = velo; p['despues'] = d
    return base(p, noche, f, 5, astro=(286, 52, 0) if noche else (286, 44, 14), estrellas=120)

# --- Cerezo ---
def cerezo(noche):
    def f(img, p, rng):
        cx = 226; pico = 128 - 62 + np.abs(x - cx) * .62 - 6 * np.exp(-((x - cx) / 7.0) ** 2) * 0
        pico = np.maximum(pico, 70 + 1.5 * np.sin(x / 2.2))
        m = (y > pico) & (y < 128); img[m] = hexa(p['cerros'][0]); img[m & (y < 84 + 5 * np.sin(x / 3.3))] = hexa(p['cerros'][1])
        cerros(img, p['cerros'][2], 119, 4, 21, 8)
    def d(img, rng, noche):
        T = p['tronco']
        for t in np.linspace(0, 1, 260):  # tronco que se inclina hacia el agua
            i, j, r = 372 - 52 * t ** 1.4, 198 - 92 * t, 6.5 - 4.2 * t; img[(np.abs(x - i) < r) & (np.abs(y - j) < 1)] = hexa(T)
        for i0, j0, i1, j1 in ((338, 130, 300, 112), (352, 158, 384, 120), (322, 108, 350, 78)):
            for t in np.linspace(0, 1, 90): img[(np.abs(x - i0 - (i1 - i0) * t) < 1.6) & (np.abs(y - j0 - (j1 - j0) * t) < 1)] = hexa(T)
        copa = np.full((H, W), 9.)
        for cx, cy, r in ((318, 92, 24), (346, 74, 27), (374, 92, 26), (296, 108, 16), (330, 62, 17), (366, 58, 19), (384, 118, 15), (286, 98, 9)): copa = np.minimum(copa, np.hypot(x - cx, (y - cy) * 1.2) / r)
        m = copa + b * .22 < .97; img[m] = hexa(p['copa'][1])
        img[m & (np.sin(x / 4.2) * np.sin(y / 3.6) + b * .9 > .25)] = hexa(p['copa'][0]); img[m & (np.sin(x / 5 + 2) * np.sin(y / 4.1 + 1) + b * .8 > .55)] = hexa(p['copa'][2])
        for _ in range(85):
            i, j = int(rng.integers(90, 384)), int(rng.integers(60, 212)); img[j, i:i + int(rng.integers(1, 3))] = hexa(p['copa'][int(rng.integers(0, 2))])
    p = dict(cielo=['#1A0F1C', '#271528', '#3B1F39', '#56304F', '#7C4768', '#A96683', '#D793A4'], estrellas=['#FBE3EA', '#BE8AA3', '#754A66'], astro=('#FCE9E6', '#EBC3C8'), cerros=['#5B3654', '#E9C6D2', '#3C2139'],
             mar=['#8C5573', '#673D59', '#482A42', '#301B2E'], brillo=('#AD7390', '#5D3751'), reflejo=('#FBDDE0', '#C98BA3'), espuma='#FBDDE4', arena=['#7E5464', '#63404F', '#46293A', '#2D1A27'], sombra='#432838', tronco='#2A1722', copa=('#F3B3C6', '#D3849F', '#FBDCE4')) if noche else \
        dict(cielo=['#F8D3DC', '#FADEE4', '#FCE8EB', '#FDF1F1', '#FEF8F5'], halo='#FFE9DC', astro=('#E9807C', '#F3A8A0'), nube=('#FFFFFF', '#F9DFE5'), cerros=['#C3AFCF', '#FFFFFF', '#D6A9BC'],
             mar=['#B9D2DC', '#A5C2D0', '#94B2C3', '#86A4B7'], brillo=('#E3EFF3', '#BDD5DF'), reflejo=('#FFE6E0', '#E9CDD5'), espuma='#FFFDFD', arena=['#F8E2D8', '#F3D4CB', '#EAC4BE', '#DFB3B1'], sombra='#D09FA2', tronco='#7A5148', copa=('#F6BACB', '#E795AF', '#FDDDE6'))
    p['despues'] = d
    return base(p, noche, f, 9, astro=(142, 46, 17.5))

# --- Ciudad ---
def ciudad(noche):
    def f(img, p, rng):
        for capa, (alto, c) in enumerate(((58, p['cerros'][0]), (40, p['cerros'][1]))):
            i = -3
            while i < W:
                an, h = int(rng.integers(9, 23)), int(rng.integers(alto // 3, alto))
                m = (x >= i) & (x < i + an) & (y >= 128 - h) & (y < 128); img[m] = hexa(c)
                if h > alto * .75: img[(x == i + an // 2) & (y >= 128 - h - 8) & (y < 128 - h)] = hexa(c)
                for vx in range(i + 2, i + an - 2, 3):
                    for vy in range(128 - h + 3, 125, 4):
                        if 0 <= vx < W and rng.random() < (.42 if noche else .7): img[vy:vy + 2, vx] = hexa(p['ventana'][int(rng.integers(0, 2))] if capa or not noche else p['ventana'][2])
                i += an + int(rng.integers(-1, 4))
    def agua(img, rng):
        if noche:
            for _ in range(46):
                i, l = int(rng.integers(0, W)), int(rng.integers(8, 30)); c = p['ventana'][int(rng.integers(0, 2))]
                for j in range(127, 127 + l, 2): img[j, max(0, i + int(rng.integers(-1, 2))):i + 2] = (img[j, max(0, i - 1)] * .35 + hexa(c) * .65).astype(np.uint8)
    p = dict(cielo=['#0E1320', '#141B2D', '#1C263E', '#293653', '#3F4B6C', '#6A6480', '#A97F78'], estrellas=['#D8DEEE', '#7F8AA8', '#475371'], astro=('#F6E4C2', '#DDBF90'), cerros=['#26304A', '#161D30'], ventana=['#F6C56B', '#FFE3A6', '#8A7A5E'],
             mar=['#3A4766', '#2A3550', '#1D263B', '#141B2B'], brillo=('#5B6988', '#2F3B58'), reflejo=('#F7DDA9', '#B08F66'), espuma='#C9CEDD', arena=['#5A5A68', '#454655', '#323442', '#22242F'], sombra='#2B2D3A') if noche else \
        dict(cielo=['#BFD4E8', '#CFDFEE', '#DFEAF3', '#EDF2F5', '#F9F5EE'], halo='#FFF2D2', astro=('#F2B84B', '#F9D58C'), nube=('#FFFFFF', '#DCE7F1'), cerros=['#B4C6D9', '#8BA3BD'], ventana=['#DCE8F2', '#F7EBD0', '#DCE8F2'],
             mar=['#9DBDD8', '#86AACA', '#749ABC', '#668BAE'], brillo=('#D5E5F1', '#A2C2DB'), reflejo=('#FFEFC9', '#D8DCD0'), espuma='#FFFFFF', arena=['#E8E2D6', '#DBD4C6', '#CCC4B5', '#BBB3A4'], sombra='#A79F91')
    p['agua'] = agua
    return base(p, noche, f, 21, astro=(300, 34, 13))

# --- Marea ---
def marea(noche):
    def f(img, p, rng):
        cerros(img, p['cerros'][0], 121, 5, 31, 12)
        img[(x > 316) & (x < 330) & (y > 74) & (y < 126)] = hexa(p['faro'][0])
        for k in (84, 100, 116): img[(x > 316) & (x < 330) & (y > k) & (y < k + 7)] = hexa(p['faro'][1])
        img[(x > 314) & (x < 332) & (y > 71) & (y < 75)] = hexa(p['cerros'][1]); img[(x > 318) & (x < 328) & (y > 62) & (y < 72)] = hexa(p['faro'][2])
        img[(np.abs(x - 323) < (y - 55) * .9) & (y > 55) & (y < 63)] = hexa(p['faro'][1])
        roca = (y > 118 - 10 * np.exp(-((x - 326) / 26.) ** 2) + np.sin(x / 3) * 2) & (y < 128) & (np.abs(x - 326) < 46); img[roca] = hexa(p['cerros'][1])
        if noche:
            haz = (x < 318) & (np.abs(y - 67 + (318 - x) * .10) < 2 + (318 - x) * .07); mezcla(img, haz & (b + .47 < .85 - (318 - x) / 420), '#FFF0C4', .3)
    def agua(img, rng):
        if noche:
            for _ in range(130):
                j = int(rng.integers(146, 171)); i = int(rng.integers(0, W - 8)); img[j, i:i + int(rng.integers(1, 6))] = hexa(rng.choice(['#5FF0DC', '#38BFC4', '#A9FFF0']))
        else:
            for cx, cy, s in ((190, 132, 1.0), (92, 129, .6)):
                for k in range(int(20 * s)): img[cy - k, cx:cx + max(1, int((20 * s - k) * .62))] = hexa('#FFFFFF'); img[cy - k, cx - max(1, int((20 * s - k) * .35)):cx] = hexa('#DDEFF4')
                img[cy + 1:cy + 4, cx - int(10 * s):cx + int(14 * s)] = hexa('#C9674A')
    p = dict(cielo=['#07131C', '#0B1D2A', '#102B3C', '#173F53', '#22596C', '#367A86', '#5FA3A2'], estrellas=['#DDF3F2', '#7FB2B8', '#3F6E7C'], astro=('#EAF6EE', '#BEDAD2'), cerros=['#14384A', '#0D2432'], faro=['#C9D8D6', '#8E4B3C', '#FFE9A8'],
             mar=['#2A6B7A', '#1A4B5C', '#103444', '#0A2331'], brillo=('#4A93A0', '#1F5668'), reflejo=('#DDF3E8', '#6FB5B4'), espuma='#9CFBEA', arena=['#3F5A61', '#2E454D', '#20333B', '#152329'], sombra='#1B2C33') if noche else \
        dict(cielo=['#AEDCE8', '#C2E5EC', '#D6EEF0', '#E8F6F3', '#F8FBF4'], halo='#FFF6D8', astro=('#F6C453', '#FBDD94'), nube=('#FFFFFF', '#D5EBF0'), cerros=['#A7D0D3', '#7C9FA6'], faro=['#FFFFFF', '#D97757', '#FFE9A8'],
             mar=['#58B9C6', '#45A7B8', '#6CC3C6', '#9FDCD2'], brillo=('#C9EEF0', '#D3F3EA'), reflejo=('#FFF4CF', '#D8F0DC'), espuma='#FFFFFF', arena=['#F8E9CB', '#F2DDB6', '#E9CFA0', '#DEC08D'], sombra='#CBAA77')
    p['agua'] = agua
    return base(p, noche, f, 3, astro=(250, 32, 14))

if __name__ == '__main__':
    d = Path(sys.argv[1]); d.mkdir(parents=True, exist_ok=True)
    for f in (bosque, aurora, marea, cerezo, ciudad):
        for hora in ('noche', 'dia'):
            chico = Image.fromarray(f(hora == 'noche')).convert('P', palette=Image.ADAPTIVE, colors=256)
            chico.save(d / f'{f.__name__}-{hora}-chico.png', optimize=True)  # muestra de Configuración
            chico.resize((W * AUMENTO, H * AUMENTO), Image.NEAREST).save(d / f'{f.__name__}-{hora}.png', optimize=True)
