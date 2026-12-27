//! Un texto que se puede editar: cursor, selección, borrado y deshacer. De una línea, o de
//! varias como las notas.
use std::ops::Range;

/// Cuánto se puede deshacer, en letras guardadas.
const MEMORIA: usize = 1_000_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Campo {
    letras: Vec<char>,
    cursor: usize,
    ancla: usize, // donde empezó la selección
    max: usize,
    varias: bool,
    antes: Vec<(Vec<char>, usize)>,
    seguido: bool, // se viene escribiendo de corrido: se deshace junto
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mueve {
    Izquierda,
    Derecha,
    Inicio,
    Fin,
}

impl Campo {
    pub fn nuevo(max: usize) -> Campo {
        Campo { max, ..Default::default() }
    }
    pub fn de_varias_lineas(max: usize) -> Campo {
        Campo { max, varias: true, ..Default::default() }
    }
    pub fn texto(&self) -> String {
        self.letras.iter().collect()
    }
    pub fn vacio(&self) -> bool {
        self.letras.iter().all(|c| c.is_whitespace())
    }
    pub fn poner(&mut self, t: &str) {
        self.letras = self.limpio(t).take(self.max).collect();
        self.antes.clear();
        self.seguido = false;
        (self.cursor, self.ancla) = (self.letras.len(), self.letras.len());
    }
    pub fn limpiar(&mut self) {
        self.poner("");
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn elegido(&self) -> Range<usize> {
        self.cursor.min(self.ancla)..self.cursor.max(self.ancla)
    }
    pub fn copiar(&self) -> String {
        self.letras[self.elegido()].iter().collect()
    }
    pub fn todo(&mut self) {
        (self.ancla, self.cursor) = (0, self.letras.len());
    }
    /// Elige la palabra donde está el cursor.
    pub fn palabra(&mut self) {
        let es_letra = |i: usize| self.letras[i].is_alphanumeric();
        let (mut a, mut b) = (self.cursor, self.cursor);
        while a > 0 && es_letra(a - 1) { a -= 1 }
        while b < self.letras.len() && es_letra(b) { b += 1 }
        (self.ancla, self.cursor) = (a, b);
    }
    /// Lo escrito hasta ese lugar, para medirlo.
    pub fn hasta(&self, i: usize) -> String {
        self.letras[..i.min(self.letras.len())].iter().collect()
    }
    /// Windows cuenta el texto de a 16 bits: un emoji vale dos.
    pub fn a_u16(&self, i: usize) -> u32 {
        self.letras[..i.min(self.letras.len())].iter().map(|c| c.len_utf16() as u32).sum()
    }
    pub fn de_u16(&self, n: u32) -> usize {
        let mut van = 0;
        self.letras.iter().position(|c| { let ya = van >= n; van += c.len_utf16() as u32; ya }).unwrap_or(self.letras.len())
    }
    pub fn largo(&self) -> usize {
        self.letras.len()
    }

    /// En una línea, los saltos quedan como espacios.
    fn limpio(&self, t: &str) -> impl Iterator<Item = char> + use<> {
        let salto = if self.varias { '\n' } else { ' ' };
        t.replace("\r\n", "\n").replace('\r', "\n").chars().map(move |c| match c { '\n' => salto, '\t' => ' ', _ => c }).filter(move |c| !c.is_control() || *c == salto).collect::<Vec<_>>().into_iter()
    }

    /// Escribe o pega: reemplaza lo elegido.
    pub fn escribir(&mut self, t: &str) {
        let letra = t.chars().count() == 1 && self.elegido().is_empty();
        // Cada palabra se deshace aparte.
        self.recordar(letra && !t.starts_with(char::is_whitespace));
        self.sacar(self.elegido());
        let cabe = self.max - self.letras.len();
        let nuevas: Vec<char> = self.limpio(t).take(cabe).collect();
        let n = nuevas.len();
        self.letras.splice(self.cursor..self.cursor, nuevas);
        let seguido = self.seguido;
        self.ir(self.cursor + n, false);
        self.seguido = seguido;
    }

    fn sacar(&mut self, r: Range<usize>) {
        self.cursor = r.start;
        self.ancla = r.start;
        self.letras.drain(r);
    }

    /// de_corrido: sigue a lo anterior, no hace falta otra copia.
    fn recordar(&mut self, de_corrido: bool) {
        if !(de_corrido && self.seguido) {
            self.antes.push((self.letras.clone(), self.cursor));
            let mut suma = 0;
            let sobra = self.antes.iter().rev().position(|a| { suma += a.0.len() + 8; suma > MEMORIA }).map_or(0, |i| self.antes.len() - i);
            self.antes.drain(..sobra);
        }
        self.seguido = de_corrido;
    }
    /// true si había algo que deshacer.
    pub fn deshacer(&mut self) -> bool {
        let Some((letras, cursor)) = self.antes.pop() else { return false };
        self.letras = letras;
        self.ir(cursor, false);
        true
    }

    /// palabra: con Ctrl, hasta donde empieza o termina la palabra.
    pub fn borrar(&mut self, atras: bool, palabra: bool) {
        let mut r = self.elegido();
        if r.is_empty() {
            let j = self.destino(if atras { Mueve::Izquierda } else { Mueve::Derecha }, palabra);
            r = self.cursor.min(j)..self.cursor.max(j);
        }
        if !r.is_empty() {
            self.recordar(false);
            self.sacar(r);
        }
    }

    pub fn ir(&mut self, i: usize, elige: bool) {
        self.seguido = false;
        self.cursor = i.min(self.letras.len());
        if !elige {
            self.ancla = self.cursor;
        }
    }

    pub fn mover(&mut self, m: Mueve, palabra: bool, elige: bool) {
        let r = self.elegido();
        // Con algo elegido, la flecha solo lo suelta hacia ese lado.
        let i = match m {
            Mueve::Izquierda if !r.is_empty() && !elige => r.start,
            Mueve::Derecha if !r.is_empty() && !elige => r.end,
            _ => self.destino(m, palabra),
        };
        self.ir(i, elige);
    }

    fn destino(&self, m: Mueve, palabra: bool) -> usize {
        let (mut i, n) = (self.cursor, self.letras.len());
        let es_letra = |i: usize| self.letras[i].is_alphanumeric();
        match m {
            Mueve::Inicio => 0,
            Mueve::Fin => n,
            Mueve::Izquierda if !palabra => i.saturating_sub(1),
            Mueve::Derecha if !palabra => (i + 1).min(n),
            Mueve::Izquierda => {
                while i > 0 && !es_letra(i - 1) { i -= 1 }
                while i > 0 && es_letra(i - 1) { i -= 1 }
                i
            }
            Mueve::Derecha => {
                while i < n && es_letra(i) { i += 1 }
                while i < n && !es_letra(i) { i += 1 }
                i
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn varias_lineas_y_deshacer() {
        let mut c = Campo::de_varias_lineas(20);
        "uno dos".chars().for_each(|l| c.escribir(&l.to_string()));
        c.escribir("\r\ntres\t4");
        assert_eq!(c.texto(), "uno dos\ntres 4");
        c.borrar(true, true);
        assert_eq!(c.texto(), "uno dos\ntres ");
        let mut pasos = vec![];
        while c.deshacer() { pasos.push(c.texto()) }
        assert_eq!(pasos, ["uno dos\ntres 4", "uno dos", "uno ", "uno", ""]);
        let mut u = Campo::nuevo(20);
        u.escribir("a\r\nb\nc");
        assert_eq!(u.texto(), "a b c");
    }

    #[test]
    fn se_edita_como_cualquier_campo() {
        let mut c = Campo::nuevo(20);
        c.escribir("hola\r\nmundo ñu");
        assert_eq!(c.texto(), "hola mundo ñu");
        c.borrar(true, true);
        assert_eq!(c.texto(), "hola mundo ");
        c.mover(Mueve::Izquierda, true, true);
        assert_eq!(c.copiar(), "mundo ");
        c.escribir("x");
        assert_eq!(c.texto(), "hola x");
        c.todo();
        c.mover(Mueve::Izquierda, false, false);
        assert_eq!((c.cursor(), c.elegido().is_empty()), (0, true));
        c.borrar(false, false);
        assert_eq!(c.texto(), "ola x");
        c.escribir(&"a".repeat(50));
        assert_eq!(c.largo(), 20);
        c.todo();
        c.borrar(false, false);
        assert!(c.vacio());
    }
}
