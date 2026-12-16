//! Núcleo do ARA 843 Motion Graphics: timeline de keyframes com easing,
//! amostragem determinística, geração de SVG animado (SMIL e CSS) e
//! exportação da especificação da cena. Sem crates externas: o parser
//! JSON mínimo abaixo lê o arquivo de cena do usuário localmente.

use std::collections::BTreeMap;

// ---------------------------------------------------------------- easing

pub const EASINGS: [&str; 6] = [
    "linear",
    "ease-in",
    "ease-out",
    "ease-in-out",
    "back-out",
    "bounce-out",
];

/// Aplica a curva de easing a `t` em [0,1]. Todas passam por (0,0) e (1,1).
pub fn aplicar_easing(nome: &str, t: f64) -> Result<f64, String> {
    let t = t.clamp(0.0, 1.0);
    let v = match nome {
        "linear" => t,
        "ease-in" => t * t * t,
        "ease-out" => 1.0 - (1.0 - t).powi(3),
        "ease-in-out" => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
            }
        }
        // back-out: ultrapassa o alvo e assenta (overshoot clássico s=1.70158).
        "back-out" => {
            let s = 1.70158_f64;
            let u = t - 1.0;
            1.0 + (s + 1.0) * u * u * u + s * u * u
        }
        "bounce-out" => {
            let (n1, d1) = (7.5625_f64, 2.75_f64);
            if t < 1.0 / d1 {
                n1 * t * t
            } else if t < 2.0 / d1 {
                let u = t - 1.5 / d1;
                n1 * u * u + 0.75
            } else if t < 2.5 / d1 {
                let u = t - 2.25 / d1;
                n1 * u * u + 0.9375
            } else {
                let u = t - 2.625 / d1;
                n1 * u * u + 0.984375
            }
        }
        outro => return Err(format!("easing desconhecido: {outro} (use {})", EASINGS.join(", "))),
    };
    Ok(v)
}

/// Equivalente CSS (cubic-bezier) de cada easing, para a especificação.
pub fn easing_css(nome: &str) -> &'static str {
    match nome {
        "ease-in" => "cubic-bezier(0.42, 0, 1, 1)",
        "ease-out" => "cubic-bezier(0, 0, 0.58, 1)",
        "ease-in-out" => "cubic-bezier(0.42, 0, 0.58, 1)",
        "back-out" => "cubic-bezier(0.34, 1.56, 0.64, 1)",
        "bounce-out" => "cubic-bezier(0.34, 1.3, 0.64, 1)",
        _ => "linear",
    }
}

// ---------------------------------------------------------------- modelo

#[derive(Debug, Clone, PartialEq)]
pub struct Keyframe {
    pub tempo: f64,
    pub valor: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trilha {
    pub propriedade: String, // x | y | opacidade | escala | rotacao
    pub easing: String,
    pub keyframes: Vec<Keyframe>,
}

impl Trilha {
    /// Valor interpolado no instante `t` (clamp fora do intervalo).
    pub fn valor_em(&self, t: f64) -> f64 {
        let kfs = &self.keyframes;
        if kfs.is_empty() {
            return 0.0;
        }
        if t <= kfs[0].tempo {
            return kfs[0].valor;
        }
        let ultimo = &kfs[kfs.len() - 1];
        if t >= ultimo.tempo {
            return ultimo.valor;
        }
        for par in kfs.windows(2) {
            let (a, b) = (&par[0], &par[1]);
            if t >= a.tempo && t <= b.tempo {
                let span = b.tempo - a.tempo;
                let u = if span <= 0.0 { 1.0 } else { (t - a.tempo) / span };
                let e = aplicar_easing(&self.easing, u).unwrap_or(u);
                return a.valor + (b.valor - a.valor) * e;
            }
        }
        ultimo.valor
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Elemento {
    pub id: String,
    pub forma: String, // circulo | retangulo | barra | texto
    pub cor: String,
    pub rotulo: String,
    pub x: f64,
    pub y: f64,
    pub largura: f64,
    pub altura: f64,
    pub trilhas: Vec<Trilha>,
}

impl Elemento {
    /// Propriedades animáveis no instante `t`, partindo dos valores base.
    pub fn amostrar(&self, t: f64) -> BTreeMap<String, f64> {
        let mut m = BTreeMap::new();
        m.insert("x".to_string(), self.x);
        m.insert("y".to_string(), self.y);
        m.insert("opacidade".to_string(), 1.0);
        m.insert("escala".to_string(), 1.0);
        m.insert("rotacao".to_string(), 0.0);
        for tr in &self.trilhas {
            m.insert(tr.propriedade.clone(), tr.valor_em(t));
        }
        m
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cena {
    pub nome: String,
    pub largura: f64,
    pub altura: f64,
    pub duracao: f64,
    pub fundo: String,
    pub elementos: Vec<Elemento>,
}

impl Cena {
    pub fn total_keyframes(&self) -> usize {
        self.elementos.iter().flat_map(|e| &e.trilhas).map(|t| t.keyframes.len()).sum()
    }
    pub fn total_trilhas(&self) -> usize {
        self.elementos.iter().map(|e| e.trilhas.len()).sum()
    }
    pub fn validar(&self) -> Result<(), String> {
        if self.duracao <= 0.0 || self.duracao > 120.0 {
            return Err("duracao deve estar entre 0 e 120 segundos".into());
        }
        if self.largura < 16.0 || self.altura < 16.0 {
            return Err("largura/altura da cena pequenas demais".into());
        }
        if self.elementos.is_empty() {
            return Err("a cena precisa de ao menos um elemento".into());
        }
        validar_cor(&self.fundo)?;
        let mut ids = Vec::new();
        for el in &self.elementos {
            if el.id.is_empty() || !el.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Err(format!("id de elemento inválido: '{}'", el.id));
            }
            if ids.contains(&el.id) {
                return Err(format!("id duplicado: {}", el.id));
            }
            ids.push(el.id.clone());
            if !["circulo", "retangulo", "barra", "texto"].contains(&el.forma.as_str()) {
                return Err(format!("forma desconhecida em {}: {}", el.id, el.forma));
            }
            validar_cor(&el.cor)?;
            for tr in &el.trilhas {
                if !["x", "y", "opacidade", "escala", "rotacao"].contains(&tr.propriedade.as_str()) {
                    return Err(format!("propriedade desconhecida: {}", tr.propriedade));
                }
                aplicar_easing(&tr.easing, 0.5)?;
                if tr.keyframes.len() < 2 {
                    return Err(format!("trilha {}.{} precisa de 2+ keyframes", el.id, tr.propriedade));
                }
                for par in tr.keyframes.windows(2) {
                    if par[1].tempo <= par[0].tempo {
                        return Err(format!("keyframes fora de ordem em {}.{}", el.id, tr.propriedade));
                    }
                }
                for kf in &tr.keyframes {
                    if kf.tempo < 0.0 || kf.tempo > self.duracao {
                        return Err(format!(
                            "keyframe em {}s fora da duração ({}s) em {}.{}",
                            kf.tempo, self.duracao, el.id, tr.propriedade
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

fn validar_cor(cor: &str) -> Result<(), String> {
    let ok = cor.len() == 7
        && cor.starts_with('#')
        && cor[1..].chars().all(|c| c.is_ascii_hexdigit());
    if ok { Ok(()) } else { Err(format!("cor inválida (esperado #RRGGBB): {cor}")) }
}

// ------------------------------------------------------------ JSON mínimo

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Num(f64),
    Txt(String),
    Lista(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Obj(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn txt(&self) -> Option<&str> {
        if let Json::Txt(s) = self { Some(s) } else { None }
    }
    pub fn num(&self) -> Option<f64> {
        if let Json::Num(n) = self { Some(*n) } else { None }
    }
    pub fn lista(&self) -> Option<&[Json]> {
        if let Json::Lista(l) = self { Some(l) } else { None }
    }
}

pub fn parse_json(fonte: &str) -> Result<Json, String> {
    let bytes: Vec<char> = fonte.chars().collect();
    let mut pos = 0usize;
    let v = parse_valor(&bytes, &mut pos)?;
    pular_espacos(&bytes, &mut pos);
    if pos != bytes.len() {
        return Err(format!("JSON: conteúdo extra na posição {pos}"));
    }
    Ok(v)
}

fn pular_espacos(b: &[char], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_valor(b: &[char], pos: &mut usize) -> Result<Json, String> {
    pular_espacos(b, pos);
    match b.get(*pos) {
        Some('{') => {
            *pos += 1;
            let mut pares = Vec::new();
            pular_espacos(b, pos);
            if b.get(*pos) == Some(&'}') {
                *pos += 1;
                return Ok(Json::Obj(pares));
            }
            loop {
                let chave = match parse_valor(b, pos)? {
                    Json::Txt(s) => s,
                    _ => return Err("JSON: chave de objeto deve ser texto".into()),
                };
                pular_espacos(b, pos);
                if b.get(*pos) != Some(&':') {
                    return Err("JSON: esperado ':'".into());
                }
                *pos += 1;
                let valor = parse_valor(b, pos)?;
                pares.push((chave, valor));
                pular_espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some('}') => {
                        *pos += 1;
                        return Ok(Json::Obj(pares));
                    }
                    _ => return Err("JSON: esperado ',' ou '}'".into()),
                }
            }
        }
        Some('[') => {
            *pos += 1;
            let mut itens = Vec::new();
            pular_espacos(b, pos);
            if b.get(*pos) == Some(&']') {
                *pos += 1;
                return Ok(Json::Lista(itens));
            }
            loop {
                itens.push(parse_valor(b, pos)?);
                pular_espacos(b, pos);
                match b.get(*pos) {
                    Some(',') => *pos += 1,
                    Some(']') => {
                        *pos += 1;
                        return Ok(Json::Lista(itens));
                    }
                    _ => return Err("JSON: esperado ',' ou ']'".into()),
                }
            }
        }
        Some('"') => Ok(Json::Txt(parse_texto(b, pos)?)),
        Some('t') => literal(b, pos, "true", Json::Bool(true)),
        Some('f') => literal(b, pos, "false", Json::Bool(false)),
        Some('n') => literal(b, pos, "null", Json::Nulo),
        Some(c) if *c == '-' || c.is_ascii_digit() => {
            let ini = *pos;
            while *pos < b.len()
                && (b[*pos].is_ascii_digit() || matches!(b[*pos], '-' | '+' | '.' | 'e' | 'E'))
            {
                *pos += 1;
            }
            let s: String = b[ini..*pos].iter().collect();
            s.parse::<f64>().map(Json::Num).map_err(|_| format!("JSON: número inválido '{s}'"))
        }
        _ => Err(format!("JSON: valor inesperado na posição {}", *pos)),
    }
}

fn literal(b: &[char], pos: &mut usize, palavra: &str, valor: Json) -> Result<Json, String> {
    for c in palavra.chars() {
        if b.get(*pos) != Some(&c) {
            return Err(format!("JSON: esperado '{palavra}'"));
        }
        *pos += 1;
    }
    Ok(valor)
}

fn parse_texto(b: &[char], pos: &mut usize) -> Result<String, String> {
    *pos += 1; // aspas iniciais
    let mut s = String::new();
    loop {
        match b.get(*pos) {
            None => return Err("JSON: texto sem fechamento".into()),
            Some('"') => {
                *pos += 1;
                return Ok(s);
            }
            Some('\\') => {
                *pos += 1;
                match b.get(*pos) {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some('r') => s.push('\r'),
                    Some('"') => s.push('"'),
                    Some('\\') => s.push('\\'),
                    Some('/') => s.push('/'),
                    Some('u') => {
                        let hex: String = b.get(*pos + 1..*pos + 5).ok_or("JSON: \\u curto")?.iter().collect();
                        let codigo = u32::from_str_radix(&hex, 16).map_err(|_| "JSON: \\u inválido")?;
                        s.push(char::from_u32(codigo).unwrap_or('?'));
                        *pos += 4;
                    }
                    _ => return Err("JSON: escape inválido".into()),
                }
                *pos += 1;
            }
            Some(c) => {
                s.push(*c);
                *pos += 1;
            }
        }
    }
}

pub fn escapar_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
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
    out
}

pub fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Número determinístico: até 4 casas, sem zeros à direita.
pub fn fmt(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { "0".to_string() } else { s }
}

// ------------------------------------------------------------- cena de JSON

pub fn cena_de_json(fonte: &str) -> Result<Cena, String> {
    let raiz = parse_json(fonte)?;
    let texto = |obj: &Json, chave: &str, padrao: &str| -> String {
        obj.get(chave).and_then(|v| v.txt()).unwrap_or(padrao).to_string()
    };
    let numero = |obj: &Json, chave: &str, padrao: f64| -> f64 {
        obj.get(chave).and_then(|v| v.num()).unwrap_or(padrao)
    };
    let mut elementos = Vec::new();
    let lista = raiz
        .get("elementos")
        .and_then(|v| v.lista())
        .ok_or("campo 'elementos' (lista) é obrigatório")?;
    for item in lista {
        let mut trilhas = Vec::new();
        if let Some(ts) = item.get("trilhas").and_then(|v| v.lista()) {
            for t in ts {
                let mut keyframes = Vec::new();
                let kfs = t
                    .get("keyframes")
                    .and_then(|v| v.lista())
                    .ok_or("trilha sem 'keyframes'")?;
                for kf in kfs {
                    // aceita [tempo, valor] ou {"tempo":..,"valor":..}
                    let (tempo, valor) = match kf {
                        Json::Lista(par) if par.len() == 2 => (
                            par[0].num().ok_or("keyframe: tempo não é número")?,
                            par[1].num().ok_or("keyframe: valor não é número")?,
                        ),
                        _ => (
                            kf.get("tempo").and_then(|v| v.num()).ok_or("keyframe sem 'tempo'")?,
                            kf.get("valor").and_then(|v| v.num()).ok_or("keyframe sem 'valor'")?,
                        ),
                    };
                    keyframes.push(Keyframe { tempo, valor });
                }
                trilhas.push(Trilha {
                    propriedade: texto(t, "propriedade", "x"),
                    easing: texto(t, "easing", "ease-in-out"),
                    keyframes,
                });
            }
        }
        elementos.push(Elemento {
            id: texto(item, "id", ""),
            forma: texto(item, "forma", "circulo"),
            cor: texto(item, "cor", "#e4572e"),
            rotulo: texto(item, "rotulo", ""),
            x: numero(item, "x", 0.0),
            y: numero(item, "y", 0.0),
            largura: numero(item, "largura", 80.0),
            altura: numero(item, "altura", 80.0),
            trilhas,
        });
    }
    let cena = Cena {
        nome: texto(&raiz, "nome", "Cena sem nome"),
        largura: numero(&raiz, "largura", 800.0),
        altura: numero(&raiz, "altura", 450.0),
        duracao: numero(&raiz, "duracao", 4.0),
        fundo: texto(&raiz, "fundo", "#f7f3e8"),
        elementos,
    };
    cena.validar()?;
    Ok(cena)
}

// ------------------------------------------------------------------- demo

fn trilha(propriedade: &str, easing: &str, pontos: &[(f64, f64)]) -> Trilha {
    Trilha {
        propriedade: propriedade.to_string(),
        easing: easing.to_string(),
        keyframes: pontos.iter().map(|(tempo, valor)| Keyframe { tempo: *tempo, valor: *valor }).collect(),
    }
}

/// Cena de demonstração fixa (data de referência 2026-12-16): vinheta de
/// marca de 4 s — círculo que entra com back-out, barra que cresce,
/// título que sobe e selo que gira assentando.
pub fn demo() -> Cena {
    Cena {
        nome: "Vinheta da marca ARA".to_string(),
        largura: 800.0,
        altura: 450.0,
        duracao: 4.0,
        fundo: "#f7f3e8".to_string(),
        elementos: vec![
            Elemento {
                id: "circulo".into(),
                forma: "circulo".into(),
                cor: "#e4572e".into(),
                rotulo: String::new(),
                x: 120.0,
                y: 225.0,
                largura: 150.0,
                altura: 150.0,
                trilhas: vec![
                    trilha("x", "back-out", &[(0.0, 120.0), (1.2, 300.0), (4.0, 300.0)]),
                    trilha("escala", "back-out", &[(0.0, 0.2), (1.2, 1.0), (4.0, 1.0)]),
                    trilha("opacidade", "ease-out", &[(0.0, 0.0), (0.6, 1.0), (4.0, 1.0)]),
                ],
            },
            Elemento {
                id: "barra".into(),
                forma: "barra".into(),
                cor: "#1d7874".into(),
                rotulo: String::new(),
                x: 400.0,
                y: 300.0,
                largura: 280.0,
                altura: 14.0,
                trilhas: vec![
                    trilha("escala", "ease-in-out", &[(0.8, 0.0), (2.4, 1.0), (4.0, 1.0)]),
                    trilha("opacidade", "linear", &[(0.8, 0.0), (1.2, 1.0), (4.0, 1.0)]),
                ],
            },
            Elemento {
                id: "titulo".into(),
                forma: "texto".into(),
                cor: "#293241".into(),
                rotulo: "ARA".into(),
                x: 400.0,
                y: 260.0,
                largura: 280.0,
                altura: 72.0,
                trilhas: vec![
                    trilha("y", "ease-out", &[(1.0, 300.0), (2.2, 240.0), (4.0, 240.0)]),
                    trilha("opacidade", "ease-out", &[(1.0, 0.0), (2.0, 1.0), (4.0, 1.0)]),
                ],
            },
            Elemento {
                id: "selo".into(),
                forma: "retangulo".into(),
                cor: "#f2b705".into(),
                rotulo: String::new(),
                x: 660.0,
                y: 110.0,
                largura: 64.0,
                altura: 64.0,
                trilhas: vec![
                    trilha("rotacao", "bounce-out", &[(2.0, -90.0), (3.6, 12.0), (4.0, 12.0)]),
                    trilha("y", "bounce-out", &[(2.0, 40.0), (3.6, 110.0), (4.0, 110.0)]),
                    trilha("opacidade", "linear", &[(2.0, 0.0), (2.4, 1.0), (4.0, 1.0)]),
                ],
            },
        ],
    }
}

/// Variante da demo com easing/duração trocados (usada pela mesa de luz).
pub fn demo_variante(easing: &str, duracao: f64) -> Result<Cena, String> {
    aplicar_easing(easing, 0.5)?;
    if !(0.5..=30.0).contains(&duracao) {
        return Err("duracao deve estar entre 0.5 e 30 segundos".into());
    }
    let mut cena = demo();
    let fator = duracao / cena.duracao;
    cena.duracao = duracao;
    for el in &mut cena.elementos {
        for tr in &mut el.trilhas {
            if tr.easing != "linear" {
                tr.easing = easing.to_string();
            }
            for kf in &mut tr.keyframes {
                kf.tempo *= fator;
            }
        }
    }
    cena.validar()?;
    Ok(cena)
}

// ------------------------------------------------------------- SVG animado

fn valores_e_tempos(cena: &Cena, tr: &Trilha) -> (String, String) {
    let valores: Vec<String> = tr.keyframes.iter().map(|k| fmt(k.valor)).collect();
    let tempos: Vec<String> = tr.keyframes.iter().map(|k| fmt(k.tempo / cena.duracao)).collect();
    (valores.join(";"), tempos.join(";"))
}

fn forma_svg(el: &Elemento, base: &BTreeMap<String, f64>) -> String {
    let (x, y) = (base["x"], base["y"]);
    match el.forma.as_str() {
        "circulo" => format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
            fmt(x), fmt(y), fmt(el.largura / 2.0), el.cor
        ),
        "texto" => format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"{}\" font-weight=\"bold\" fill=\"{}\">{}</text>",
            fmt(x), fmt(y), fmt(el.altura), el.cor, escapar_xml(&el.rotulo)
        ),
        _ => format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\"/>",
            fmt(x), fmt(y), fmt(el.largura), fmt(el.altura),
            fmt((el.altura / 2.0).min(10.0)), el.cor
        ),
    }
}

/// SVG animado com SMIL (`<animate>` / `<animateTransform>`), em loop.
pub fn gerar_svg_smil(cena: &Cena) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" role=\"img\" aria-label=\"{}\">\n",
        fmt(cena.largura), fmt(cena.altura), fmt(cena.largura), fmt(cena.altura),
        escapar_xml(&cena.nome)
    ));
    s.push_str(&format!("  <title>{}</title>\n", escapar_xml(&cena.nome)));
    s.push_str(&format!(
        "  <rect width=\"{}\" height=\"{}\" fill=\"{}\"/>\n",
        fmt(cena.largura), fmt(cena.altura), cena.fundo
    ));
    for el in &cena.elementos {
        let base = el.amostrar(0.0);
        let tem_opacidade = el.trilhas.iter().any(|t| t.propriedade == "opacidade");
        let op = if tem_opacidade { String::new() } else { format!(" opacity=\"{}\"", fmt(base["opacidade"])) };
        s.push_str(&format!("  <g id=\"{}\"{op}>\n", el.id));
        // transformações (escala/rotação) em grupos aninhados próprios
        let mut fechamentos = 0;
        for tr in &el.trilhas {
            let (valores, tempos) = valores_e_tempos(cena, tr);
            let comum = format!(
                "values=\"{valores}\" keyTimes=\"{tempos}\" dur=\"{}s\" repeatCount=\"indefinite\"",
                fmt(cena.duracao)
            );
            match tr.propriedade.as_str() {
                "escala" => {
                    s.push_str(&format!(
                        "    <g transform=\"translate({} {}) scale({}) translate({} {})\">\n      <animateTransform attributeName=\"transform\" type=\"scale\" additive=\"sum\" {comum}/>\n",
                        fmt(base["x"]), fmt(base["y"]), fmt(base["escala"]),
                        fmt(-base["x"]), fmt(-base["y"])
                    ));
                    fechamentos += 1;
                }
                "rotacao" => {
                    let valores_rot: Vec<String> = tr.keyframes.iter()
                        .map(|k| format!("{} {} {}", fmt(k.valor), fmt(base["x"]), fmt(base["y"])))
                        .collect();
                    let comum_rot = format!(
                        "values=\"{}\" keyTimes=\"{tempos}\" dur=\"{}s\" repeatCount=\"indefinite\"",
                        valores_rot.join(";"), fmt(cena.duracao));
                    s.push_str(&format!(
                        "    <g transform=\"rotate({} {} {})\">\n      <animateTransform attributeName=\"transform\" type=\"rotate\" {comum_rot}/>\n",
                        fmt(base["rotacao"]), fmt(base["x"]), fmt(base["y"])
                    ));
                    fechamentos += 1;
                }
                _ => {}
            }
        }
        s.push_str(&format!("    {}\n", forma_svg(el, &base)));
        for tr in &el.trilhas {
            let (valores, tempos) = valores_e_tempos(cena, tr);
            let comum = format!(
                "values=\"{valores}\" keyTimes=\"{tempos}\" dur=\"{}s\" repeatCount=\"indefinite\"",
                fmt(cena.duracao)
            );
            let atributo = match tr.propriedade.as_str() {
                "x" if el.forma == "circulo" => Some("cx"),
                "y" if el.forma == "circulo" => Some("cy"),
                "x" => Some("x"),
                "y" => Some("y"),
                "opacidade" => Some("opacity"),
                _ => None,
            };
            if let Some(attr) = atributo {
                // <animate> precisa ser filho do elemento animado: usamos um
                // marcador substituído abaixo para manter a forma simples.
                s.push_str(&format!("    <!--animate:{attr}:{comum}-->\n"));
            }
        }
        for _ in 0..fechamentos {
            s.push_str("    </g>\n");
        }
        s.push_str("  </g>\n");
    }
    s.push_str("</svg>\n");
    // Move os marcadores para dentro da forma (antes de "/>" ou "</text>").
    mover_animacoes(&s)
}

/// Reescreve marcadores `<!--animate:...-->` como filhos da forma anterior,
/// convertendo `<circle .../>` em `<circle ...><animate .../></circle>`.
fn mover_animacoes(svg: &str) -> String {
    let mut saida: Vec<String> = Vec::new();
    for linha in svg.lines() {
        let aparada = linha.trim();
        if let Some(resto) = aparada.strip_prefix("<!--animate:").and_then(|r| r.strip_suffix("-->")) {
            let (attr, comum) = resto.split_once(':').unwrap_or((resto, ""));
            let anim = format!("<animate attributeName=\"{attr}\" {comum}/>");
            // acha a última linha de forma e injeta antes do fechamento
            for anterior in saida.iter_mut().rev() {
                if anterior.trim_end().ends_with("/>") && !anterior.contains("<animate") {
                    let corte = anterior.rfind("/>").unwrap();
                    let (inicio, _) = anterior.split_at(corte);
                    let tag = inicio.trim_start().trim_start_matches('<').split_whitespace().next().unwrap_or("g");
                    *anterior = format!("{inicio}>{anim}</{tag}>");
                    break;
                }
                if anterior.contains("</text>") {
                    *anterior = anterior.replace("</text>", &format!("{anim}</text>"));
                    break;
                }
                if anterior.contains("<animate") && anterior.contains("</") {
                    // segunda animação da mesma forma: entra antes do fechamento
                    let corte = anterior.rfind("</").unwrap();
                    anterior.insert_str(corte, &anim);
                    break;
                }
            }
        } else {
            saida.push(linha.to_string());
        }
    }
    saida.join("\n") + "\n"
}

/// SVG animado com CSS (`@keyframes` + `animation`), alternativa ao SMIL.
pub fn gerar_svg_css(cena: &Cena) -> String {
    let mut estilo = String::new();
    let mut corpo = String::new();
    for el in &cena.elementos {
        let base = el.amostrar(0.0);
        let mut animacoes: Vec<String> = Vec::new();
        for tr in &el.trilhas {
            let nome = format!("{}-{}", el.id, tr.propriedade);
            estilo.push_str(&format!("    @keyframes {nome} {{\n"));
            for kf in &tr.keyframes {
                let pct = fmt(kf.tempo / cena.duracao * 100.0);
                let decl = match tr.propriedade.as_str() {
                    "opacidade" => format!("opacity: {}", fmt(kf.valor)),
                    "x" => format!("transform: translateX({}px)", fmt(kf.valor - base["x"])),
                    "y" => format!("transform: translateY({}px)", fmt(kf.valor - base["y"])),
                    "escala" => format!("transform: scale({})", fmt(kf.valor)),
                    "rotacao" => format!("transform: rotate({}deg)", fmt(kf.valor)),
                    _ => String::new(),
                };
                estilo.push_str(&format!("      {pct}% {{ {decl}; }}\n"));
            }
            estilo.push_str("    }\n");
            animacoes.push(format!(
                "{nome} {}s {} infinite",
                fmt(cena.duracao),
                easing_css(&tr.easing)
            ));
        }
        corpo.push_str(&format!(
            "  <g id=\"{}\" style=\"animation: {}; transform-origin: {}px {}px; opacity: {}\">\n    {}\n  </g>\n",
            el.id,
            animacoes.join(", "),
            fmt(base["x"]),
            fmt(base["y"]),
            fmt(base["opacidade"]),
            forma_svg(el, &base)
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" role=\"img\" aria-label=\"{}\">\n  <title>{}</title>\n  <style>\n{estilo}  </style>\n  <rect width=\"{}\" height=\"{}\" fill=\"{}\"/>\n{corpo}</svg>\n",
        fmt(cena.largura), fmt(cena.altura), fmt(cena.largura), fmt(cena.altura),
        escapar_xml(&cena.nome), escapar_xml(&cena.nome),
        fmt(cena.largura), fmt(cena.altura), cena.fundo
    )
}

// ------------------------------------------------------- especificação/JSON

/// Especificação exportável da cena (para handoff a vídeo/interface).
pub fn especificacao_json(cena: &Cena) -> String {
    let mut s = String::new();
    s.push_str("{\n");
    s.push_str(&format!("  \"nome\": \"{}\",\n", escapar_json(&cena.nome)));
    s.push_str(&format!(
        "  \"palco\": {{\"largura\": {}, \"altura\": {}, \"fundo\": \"{}\"}},\n",
        fmt(cena.largura), fmt(cena.altura), cena.fundo
    ));
    s.push_str(&format!(
        "  \"duracao_s\": {}, \"loop\": true, \"quadros_a_30fps\": {},\n",
        fmt(cena.duracao),
        (cena.duracao * 30.0).round() as i64
    ));
    s.push_str("  \"elementos\": [\n");
    for (i, el) in cena.elementos.iter().enumerate() {
        s.push_str(&format!(
            "    {{\"id\": \"{}\", \"forma\": \"{}\", \"cor\": \"{}\", \"trilhas\": [",
            el.id, el.forma, el.cor
        ));
        let trilhas: Vec<String> = el
            .trilhas
            .iter()
            .map(|tr| {
                let kfs: Vec<String> = tr
                    .keyframes
                    .iter()
                    .map(|k| format!("{{\"t\": {}, \"valor\": {}}}", fmt(k.tempo), fmt(k.valor)))
                    .collect();
                format!(
                    "{{\"propriedade\": \"{}\", \"easing\": \"{}\", \"css\": \"{}\", \"keyframes\": [{}]}}",
                    tr.propriedade, tr.easing, easing_css(&tr.easing), kfs.join(", ")
                )
            })
            .collect();
        s.push_str(&trilhas.join(", "));
        s.push_str(if i + 1 < cena.elementos.len() { "]},\n" } else { "]}\n" });
    }
    s.push_str("  ]\n}\n");
    s
}

/// Amostras da cena em instantes dados, como JSON compacto.
pub fn amostras_json(cena: &Cena, instantes: &[f64]) -> String {
    let partes: Vec<String> = instantes
        .iter()
        .map(|t| {
            let els: Vec<String> = cena
                .elementos
                .iter()
                .map(|el| {
                    let props: Vec<String> = el
                        .amostrar(*t)
                        .iter()
                        .map(|(k, v)| format!("\"{k}\": {}", fmt(*v)))
                        .collect();
                    format!("\"{}\": {{{}}}", el.id, props.join(", "))
                })
                .collect();
            format!("{{\"t\": {}, \"elementos\": {{{}}}}}", fmt(*t), els.join(", "))
        })
        .collect();
    format!("[{}]", partes.join(", "))
}

/// JSON da demo/API: cena resumida + amostras + SVG SMIL embutido.
pub fn cena_json(cena: &Cena) -> String {
    let instantes: Vec<f64> = (0..=4).map(|i| cena.duracao * i as f64 / 4.0).collect();
    format!(
        "{{\"nome\":\"{}\",\"duracao\":{},\"largura\":{},\"altura\":{},\"elementos\":{},\"trilhas\":{},\"keyframes\":{},\"amostras\":{},\"svg\":\"{}\",\"especificacao\":{}}}",
        escapar_json(&cena.nome),
        fmt(cena.duracao),
        fmt(cena.largura),
        fmt(cena.altura),
        cena.elementos.len(),
        cena.total_trilhas(),
        cena.total_keyframes(),
        amostras_json(cena, &instantes),
        escapar_json(&gerar_svg_smil(cena)),
        especificacao_json(cena).trim()
    )
}

pub fn demo_json() -> String {
    cena_json(&demo())
}

/// Resumo em texto (CLI demo / gerar).
pub fn resumo(cena: &Cena) -> String {
    let mut s = format!(
        "Cena \"{}\" · {}×{} · {}s em loop · {} elementos · {} trilhas · {} keyframes\n",
        cena.nome,
        fmt(cena.largura),
        fmt(cena.altura),
        fmt(cena.duracao),
        cena.elementos.len(),
        cena.total_trilhas(),
        cena.total_keyframes()
    );
    for el in &cena.elementos {
        s.push_str(&format!("  {} ({}, {}):\n", el.id, el.forma, el.cor));
        for tr in &el.trilhas {
            let pontos: Vec<String> = tr
                .keyframes
                .iter()
                .map(|k| format!("{}s→{}", fmt(k.tempo), fmt(k.valor)))
                .collect();
            s.push_str(&format!(
                "    {:10} {:12} {}\n",
                tr.propriedade,
                tr.easing,
                pontos.join("  ")
            ));
        }
    }
    let meio = cena.duracao / 2.0;
    s.push_str(&format!("Amostra em t={}s:\n", fmt(meio)));
    for el in &cena.elementos {
        let a = el.amostrar(meio);
        s.push_str(&format!(
            "  {:10} x={} y={} opacidade={} escala={} rotacao={}\n",
            el.id,
            fmt(a["x"]),
            fmt(a["y"]),
            fmt(a["opacidade"]),
            fmt(a["escala"]),
            fmt(a["rotacao"])
        ));
    }
    s
}
