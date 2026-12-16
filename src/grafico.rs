//! Gráfico determinístico do ARA 843: a régua da timeline da demo com
//! uma faixa por trilha, losangos de keyframe e as curvas de easing.

use crate::nucleo::{aplicar_easing, demo, escapar_xml, fmt, EASINGS};

const CORES: [&str; 6] = ["#e4572e", "#1d7874", "#f2b705", "#293241", "#7fb069", "#bc4b51"];

pub fn grafico_svg() -> String {
    let cena = demo();
    let (largura, margem) = (960.0, 170.0);
    let trilhas: Vec<_> = cena
        .elementos
        .iter()
        .flat_map(|el| el.trilhas.iter().map(move |tr| (el, tr)))
        .collect();
    let altura_faixa = 34.0;
    let topo = 92.0;
    let altura = topo + trilhas.len() as f64 * altura_faixa + 210.0;
    let x_de = |t: f64| margem + t / cena.duracao * (largura - margem - 40.0);

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" font-family=\"Georgia,serif\">\n",
        fmt(largura), fmt(altura), fmt(largura), fmt(altura)
    ));
    s.push_str(&format!(
        "  <rect width=\"{}\" height=\"{}\" fill=\"#f7f3e8\"/>\n",
        fmt(largura), fmt(altura)
    ));
    s.push_str("  <text x=\"40\" y=\"44\" font-size=\"26\" font-weight=\"bold\" fill=\"#293241\">ARA 843 · Motion Graphics — timeline da vinheta</text>\n");
    s.push_str(&format!(
        "  <text x=\"40\" y=\"68\" font-size=\"14\" fill=\"#5a6472\">cena “{}” · {}s em loop · {} trilhas · {} keyframes (losangos)</text>\n",
        escapar_xml(&cena.nome), fmt(cena.duracao), cena.total_trilhas(), cena.total_keyframes()
    ));
    // régua de segundos
    for seg in 0..=(cena.duracao as i64) {
        let x = x_de(seg as f64);
        s.push_str(&format!(
            "  <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#cbbf9f\" stroke-dasharray=\"3 4\"/>\n  <text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"#5a6472\" text-anchor=\"middle\">{}s</text>\n",
            fmt(x), fmt(topo - 8.0), fmt(x),
            fmt(topo + trilhas.len() as f64 * altura_faixa),
            fmt(x), fmt(topo - 14.0), seg
        ));
    }
    for (i, (el, tr)) in trilhas.iter().enumerate() {
        let y = topo + i as f64 * altura_faixa;
        let cor = CORES[i % CORES.len()];
        s.push_str(&format!(
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" opacity=\"0.08\"/>\n",
            fmt(margem), fmt(y), fmt(largura - margem - 40.0), fmt(altura_faixa - 6.0), cor
        ));
        s.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"#293241\" text-anchor=\"end\">{} · {}</text>\n",
            fmt(margem - 12.0), fmt(y + 18.0), escapar_xml(&el.id), tr.propriedade
        ));
        let ini = tr.keyframes.first().map(|k| k.tempo).unwrap_or(0.0);
        let fim = tr.keyframes.last().map(|k| k.tempo).unwrap_or(cena.duracao);
        s.push_str(&format!(
            "  <line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"3\" stroke-linecap=\"round\"/>\n",
            fmt(x_de(ini)), fmt(y + 14.0), fmt(x_de(fim)), fmt(y + 14.0), cor
        ));
        for kf in &tr.keyframes {
            let (cx, cy, r) = (x_de(kf.tempo), y + 14.0, 7.0);
            s.push_str(&format!(
                "  <polygon points=\"{},{} {},{} {},{} {},{}\" fill=\"#fffdf4\" stroke=\"{}\" stroke-width=\"2\"/>\n",
                fmt(cx), fmt(cy - r), fmt(cx + r), fmt(cy), fmt(cx), fmt(cy + r), fmt(cx - r), fmt(cy), cor
            ));
        }
        s.push_str(&format!(
            "  <text x=\"{}\" y=\"{}\" font-size=\"11\" font-style=\"italic\" fill=\"#5a6472\">{}</text>\n",
            fmt(largura - 34.0), fmt(y + 18.0), tr.easing
        ));
    }
    // curvas de easing
    let base_y = topo + trilhas.len() as f64 * altura_faixa + 46.0;
    s.push_str(&format!(
        "  <text x=\"40\" y=\"{}\" font-size=\"16\" font-weight=\"bold\" fill=\"#293241\">Curvas de easing</text>\n",
        fmt(base_y - 14.0)
    ));
    for (i, nome) in EASINGS.iter().enumerate() {
        let ox = 40.0 + i as f64 * 152.0;
        let (w, h) = (128.0, 96.0);
        s.push_str(&format!(
            "  <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#fffdf4\" stroke=\"#cbbf9f\"/>\n",
            fmt(ox), fmt(base_y), fmt(w), fmt(h)
        ));
        let pontos: Vec<String> = (0..=32)
            .map(|j| {
                let t = j as f64 / 32.0;
                let v = aplicar_easing(nome, t).unwrap_or(t).clamp(-0.15, 1.15);
                format!("{},{}", fmt(ox + t * w), fmt(base_y + h - (v + 0.15) / 1.3 * h))
            })
            .collect();
        s.push_str(&format!(
            "  <polyline points=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\"/>\n  <text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"#293241\" text-anchor=\"middle\">{}</text>\n",
            pontos.join(" "), CORES[i % CORES.len()], fmt(ox + w / 2.0), fmt(base_y + h + 20.0), nome
        ));
    }
    s.push_str("</svg>\n");
    s
}
