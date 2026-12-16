use ara843::{grafico, nucleo, web};

const EXEMPLO: &str = include_str!("../exemplo/cena.json");

#[test]
fn easings_passam_pelas_pontas() {
    for nome in nucleo::EASINGS {
        assert!(nucleo::aplicar_easing(nome, 0.0).unwrap().abs() < 1e-9, "{nome} em 0");
        assert!((nucleo::aplicar_easing(nome, 1.0).unwrap() - 1.0).abs() < 1e-9, "{nome} em 1");
    }
    assert!(nucleo::aplicar_easing("inexistente", 0.5).is_err());
}

#[test]
fn easing_linear_e_meio_e_back_out_ultrapassa() {
    assert!((nucleo::aplicar_easing("linear", 0.5).unwrap() - 0.5).abs() < 1e-9);
    assert!(nucleo::aplicar_easing("ease-in", 0.5).unwrap() < 0.5);
    assert!(nucleo::aplicar_easing("ease-out", 0.5).unwrap() > 0.5);
    // back-out passa de 1 antes de assentar
    assert!(nucleo::aplicar_easing("back-out", 0.8).unwrap() > 1.0);
}

#[test]
fn trilha_interpola_e_faz_clamp() {
    let cena = nucleo::demo();
    let circulo = &cena.elementos[0];
    let x = circulo.trilhas.iter().find(|t| t.propriedade == "x").unwrap();
    assert_eq!(x.valor_em(-5.0), 120.0);
    assert_eq!(x.valor_em(99.0), 300.0);
    assert_eq!(x.valor_em(0.0), 120.0);
    assert_eq!(x.valor_em(1.2), 300.0);
    let meio = x.valor_em(0.6);
    assert!(meio > 120.0 && meio < 320.0, "meio do caminho: {meio}");
}

#[test]
fn amostragem_da_demo_nos_extremos() {
    let cena = nucleo::demo();
    let titulo = cena.elementos.iter().find(|e| e.id == "titulo").unwrap();
    assert_eq!(titulo.amostrar(0.0)["opacidade"], 0.0);
    assert_eq!(titulo.amostrar(4.0)["opacidade"], 1.0);
    assert_eq!(titulo.amostrar(4.0)["y"], 240.0);
    let selo = cena.elementos.iter().find(|e| e.id == "selo").unwrap();
    assert_eq!(selo.amostrar(4.0)["rotacao"], 12.0);
}

#[test]
fn demo_e_deterministica() {
    assert_eq!(nucleo::demo_json(), nucleo::demo_json());
    assert_eq!(nucleo::resumo(&nucleo::demo()), nucleo::resumo(&nucleo::demo()));
    let cena = nucleo::demo();
    assert_eq!(cena.elementos.len(), 4);
    assert_eq!(cena.total_trilhas(), 10);
    assert_eq!(cena.total_keyframes(), 30);
}

#[test]
fn svg_smil_tem_animate_keytimes_e_loop() {
    let svg = nucleo::gerar_svg_smil(&nucleo::demo());
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("<animate attributeName=\"cx\""));
    assert!(svg.contains("<animate attributeName=\"opacity\""));
    assert!(svg.contains("<animateTransform attributeName=\"transform\" type=\"scale\""));
    assert!(svg.contains("type=\"rotate\""));
    assert!(svg.contains("keyTimes=\"0;0.3;1\"")); // x do círculo: 0, 1.2/4, 4/4
    assert!(svg.contains("dur=\"4s\""));
    assert!(svg.contains("repeatCount=\"indefinite\""));
    assert!(svg.contains(">ARA<") || svg.contains(">ARA<animate"));
    assert_eq!(svg, nucleo::gerar_svg_smil(&nucleo::demo()));
}

#[test]
fn svg_css_tem_keyframes_e_cubic_bezier() {
    let svg = nucleo::gerar_svg_css(&nucleo::demo());
    assert!(svg.contains("@keyframes circulo-x"));
    assert!(svg.contains("30% {"));
    assert!(svg.contains("cubic-bezier(0.34, 1.56, 0.64, 1)")); // back-out
    assert!(svg.contains("animation:"));
}

#[test]
fn especificacao_exporta_trilhas_e_quadros() {
    let spec = nucleo::especificacao_json(&nucleo::demo());
    assert!(spec.contains("\"duracao_s\": 4"));
    assert!(spec.contains("\"quadros_a_30fps\": 120"));
    assert!(spec.contains("\"propriedade\": \"rotacao\""));
    assert!(spec.contains("\"easing\": \"bounce-out\""));
    // especificação é JSON válido para o nosso próprio parser
    assert!(nucleo::parse_json(&spec).is_ok());
}

#[test]
fn cena_do_exemplo_carrega_e_gera() {
    let cena = nucleo::cena_de_json(EXEMPLO).unwrap();
    assert_eq!(cena.elementos.len(), 3);
    assert_eq!(cena.duracao, 3.0);
    let svg = nucleo::gerar_svg_smil(&cena);
    assert!(svg.contains("CANAL ARA"));
    assert!(svg.contains("viewBox=\"0 0 1280 720\""));
}

#[test]
fn validacao_rejeita_cenas_ruins() {
    // keyframe fora da duração
    let ruim = EXEMPLO.replace("[1.8,1],[3,1]", "[1.8,1],[9,1]");
    assert!(nucleo::cena_de_json(&ruim).is_err());
    // forma desconhecida
    assert!(nucleo::cena_de_json(&EXEMPLO.replace("\"circulo\"", "\"triangulo\"")).is_err());
    // cor inválida
    assert!(nucleo::cena_de_json(&EXEMPLO.replace("#f2b705", "amarelo")).is_err());
    // sem elementos
    assert!(nucleo::cena_de_json("{\"nome\":\"x\"}").is_err());
    // JSON quebrado
    assert!(nucleo::cena_de_json("{oops").is_err());
}

#[test]
fn variante_troca_easing_e_duracao() {
    let cena = nucleo::demo_variante("ease-in-out", 8.0).unwrap();
    assert_eq!(cena.duracao, 8.0);
    assert!(cena.elementos[0].trilhas.iter().all(|t| t.easing == "ease-in-out"));
    assert_eq!(cena.elementos[0].trilhas[0].keyframes[1].tempo, 2.4);
    assert!(nucleo::demo_variante("voando", 4.0).is_err());
    assert!(nucleo::demo_variante("linear", 0.1).is_err());
}

#[test]
fn grafico_deterministico_com_timeline_e_curvas() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("timeline da vinheta"));
    assert!(g.contains("Curvas de easing"));
    for nome in nucleo::EASINGS {
        assert!(g.contains(nome), "curva {nome}");
    }
    assert!(g.contains("<polygon")); // losangos de keyframe
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let (status, _, corpo) = web::tratar("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara843\",\"porta\":8430}");

    let (status, tipo, corpo) = web::tratar("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("application/json"));
    assert!(corpo.contains("\"nome\":\"Vinheta da marca ARA\""));
    assert!(corpo.contains("<animate"));

    // POST variante da mesa de luz
    let (status, _, corpo) =
        web::tratar("POST", "/api/gerar", "{\"easing\":\"bounce-out\",\"duracao\":6}");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"duracao\":6"));
    assert!(corpo.contains("bounce-out"));

    // POST cena completa
    let (status, _, corpo) = web::tratar("POST", "/api/gerar", EXEMPLO);
    assert_eq!(status, 200);
    assert!(corpo.contains("CANAL ARA"));

    // POST inválido -> 400 com erro
    let (status, _, corpo) = web::tratar("POST", "/api/gerar", "{\"easing\":\"voando\"}");
    assert_eq!(status, 400);
    assert!(corpo.contains("\"erro\""));

    let (status, tipo, corpo) = web::tratar("GET", "/", "");
    assert_eq!(status, 200);
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("Mesa de Luz"));
    assert!(corpo.contains("acetato"));
    assert!(corpo.contains("playhead"));

    let (status, _, _) = web::tratar("GET", "/nada", "");
    assert_eq!(status, 404);
}
