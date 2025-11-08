use se_config_parser::{SeConfigVec, SeConfig};

fn main() {
    let se_config_vec = SeConfigVec::new("config.se");
    let se_config = SeConfig::new(&se_config_vec, "Shen");
    println!("非嵌套");
    let name = se_config.get_string("Name");
    println!("{}", name);
    let qq = se_config.get_i64("QQ");
    println!("{}", qq);
    let online = se_config.get_bool("Online");
    println!("{}", online);
    println!("...........................");
    println!("嵌套");
    let se_config = SeConfig::new(&se_config_vec, "Shen/Eternity");
    let name = se_config.get_string("Name");
    println!("{}", name);
    let qq = se_config.get_i64("QQ");
    println!("{}", qq);
    let online = se_config.get_bool("Online");
    println!("{}", online);
}
