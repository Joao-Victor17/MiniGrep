use clap::Parser;
use std::{
    env,
    fs::File,
    io::{self, BufRead},
};

fn read_lines(file_path: &String) -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open(file_path)?;
    Ok(io::BufReader::new(file).lines())
}

#[derive(Parser)]
#[command(name = "Mini-Grep")]
#[command(version = "1.0")]
struct Cli {
    /// Expressão que deseja buscar
    expression: String,

    /// Arquivos de busca
    file: Vec<String>,
}
fn main() {
    let mut args: Vec<String> = env::args().collect();
    let cli = Cli::parse();

    // Remove o nome do programa
    args.reverse();
    args.pop();
    args.reverse();

    // Remove a expressão e salva em uma variável
    // O próprio clap já trata caso não haja nenhuma expressão, logo expression nunca será vazio
    let expression = args.remove(0);

    // Percorre o vetor de arquivos
    for i in 0..args.len() {
        //Verifica se tem alguma linha no arquivo e armazena no Buffer com a variável lines
        if let Ok(lines) = read_lines(&args[i]) {
            // percorre as linhas
            for line in lines {
                // Verifica se na linha contém a expressão
                if line.as_ref().unwrap().contains(&expression) {
                    println!("{}", line.unwrap());
                }
            }
        }
        println!();
    }
}
