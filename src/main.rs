use ara843::{grafico, nucleo, web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 843 Motion Graphics — keyframes com easing virando SVG animado.

Uso:
  ara843 demo [--json]                 vinheta de marca determinística (4s)
  ara843 gerar <cena.json> [--svg saida.svg] [--css] [--spec spec.json]
                                       gera o SVG animado da cena (SMIL; --css p/ CSS)
  ara843 grafico [arquivo]             timeline + curvas de easing em SVG
  ara843 serve [--porta 8430]          mesa de luz em 127.0.0.1:8430
  ara843 --version | --help
";

fn valor(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|p| p[0] == nome).map(|p| p[1].clone())
}

fn escrever(arquivo: &str, conteudo: &str) -> Result<(), String> {
    if let Some(pasta) = std::path::Path::new(arquivo).parent() {
        if !pasta.as_os_str().is_empty() {
            std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(arquivo, conteudo).map_err(|e| e.to_string())
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("demo") => {
            let cena = nucleo::demo();
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::cena_json(&cena));
            } else {
                println!("ARA 843 · Motion Graphics — demo determinística (2026-12-16)");
                print!("{}", nucleo::resumo(&cena));
                println!(
                    "SVG SMIL: {} bytes · SVG CSS: {} bytes",
                    nucleo::gerar_svg_smil(&cena).len(),
                    nucleo::gerar_svg_css(&cena).len()
                );
            }
        }
        Some("gerar") => {
            let caminho = args
                .get(1)
                .filter(|a| !a.starts_with("--"))
                .cloned()
                .ok_or_else(|| "uso: ara843 gerar <cena.json> [--svg saida.svg] [--css] [--spec spec.json]".to_string())?;
            let fonte = std::fs::read_to_string(&caminho)
                .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
            let cena = nucleo::cena_de_json(&fonte)?;
            print!("{}", nucleo::resumo(&cena));
            let css = args.iter().any(|a| a == "--css");
            let svg = if css { nucleo::gerar_svg_css(&cena) } else { nucleo::gerar_svg_smil(&cena) };
            match valor(&args, "--svg") {
                Some(arquivo) => {
                    escrever(&arquivo, &svg)?;
                    println!(
                        "SVG animado ({}) escrito em {arquivo} ({} bytes)",
                        if css { "CSS" } else { "SMIL" },
                        svg.len()
                    );
                }
                None => print!("{svg}"),
            }
            if let Some(spec) = valor(&args, "--spec") {
                escrever(&spec, &nucleo::especificacao_json(&cena))?;
                println!("especificação escrita em {spec}");
            }
        }
        Some("grafico") => {
            let arquivo = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            escrever(&arquivo, &grafico::grafico_svg())?;
            println!("gráfico escrito em {arquivo}");
        }
        Some("serve") => {
            let porta: u16 = valor(&args, "--porta")
                .map(|v| v.parse().map_err(|_| "porta inválida".to_string()))
                .transpose()?
                .unwrap_or(8430);
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        Some("--version") | Some("-V") => println!("ARA 843 Motion Graphics {VERSAO}"),
        Some("--help") | Some("-h") => print!("{AJUDA}"),
        Some(outro) => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
