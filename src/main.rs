pub(crate) mod rle;
use std::{env::args};
use std::time::Instant;

fn main() -> Result<(), String>{
    let args = args().collect::<Vec<String>>();
    if args.len() == 1 {
        let str = format!(
r"Параметры запуска:
zip 'path-to-file' 'path-to-save' - сжать файл 'path-to-file', сохранить его в 'path-to-save' (кавычки не писать)
unzip 'path-to-file' 'path-to-save' - распаковать файл 'path-to-file', сохранить его в 'path-to-save' (кавычки не писать)
            
Сокращения команд:
z = zip
uz = unzip"
        );
        println!("{str}");
        return Ok(());
    }
    else if args.len() < 4 {
        println!("Недостаточно аргументов");
        return Ok(());
    }
    if args[1] == "zip".to_string() || args[1] == "z".to_string() {
        let time = Instant::now();
        let r = rle::zip_file(args[2].clone(), args[3].clone());
        let elapsed = time.elapsed().as_millis();
        if r.is_ok() {
            println!("Elapsed {elapsed} ms");
        }
        return r;
    }
    else if args[1] == "unzip".to_string() || args[1] == "uz".to_string() {
        let time = Instant::now();
        let r = rle::unzip_file(args[2].clone(), args[3].clone());
        let elapsed = time.elapsed().as_millis();
        if r.is_ok() {
            println!("Elapsed {elapsed} ms");
        }
        return r;        
    }
    Err("некорретные аргументы".to_string())
}
