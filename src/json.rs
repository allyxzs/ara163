//! JSON mínimo (só stdlib): parser recursivo + escape para saída.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn bool(&self) -> bool {
        matches!(self, Valor::Bool(true))
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| "JSON terminou de repente".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}' na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("texto JSON sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4).ok_or("\\u curto")?,
                            )
                            .map_err(|_| "\\u inválido")?;
                            let codigo =
                                u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape JSON desconhecido".into()),
                    }
                }
                _ => {
                    // copia o caractere UTF-8 inteiro
                    let inicio = self.pos - 1;
                    let mut fim = self.pos;
                    while fim < self.bytes.len() && (self.bytes[fim] & 0xC0) == 0x80 {
                        fim += 1;
                    }
                    out.push_str(
                        std::str::from_utf8(&self.bytes[inicio..fim])
                            .map_err(|_| "UTF-8 inválido no JSON")?,
                    );
                    self.pos = fim;
                }
            }
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut mapa = BTreeMap::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    let chave = self.texto()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    mapa.insert(chave, v);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        _ => return Err("esperava ',' ou '}' em objeto".into()),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut lista = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(lista));
                }
                loop {
                    lista.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(lista));
                        }
                        _ => return Err("esperava ',' ou ']' em lista".into()),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => {
                let inicio = self.pos;
                while self.pos < self.bytes.len()
                    && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
                {
                    self.pos += 1;
                }
                let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos])
                    .map_err(|_| "número inválido")?;
                trecho
                    .parse::<f64>()
                    .map(Valor::Numero)
                    .map_err(|_| format!("número inválido: {trecho}"))
            }
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser {
        bytes: entrada.as_bytes(),
        pos: 0,
    };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err("sobrou conteúdo depois do JSON".into());
    }
    Ok(v)
}
