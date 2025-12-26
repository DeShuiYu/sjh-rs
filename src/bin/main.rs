use sjh_rs::parse_json;

fn main() {
    // 1. 原始 JSON 数据
    let json_data = r#"["apple", "banana", "cherry"]"#;

    println!("json data: {:?}", json_data);
    println!("parse result:{:?}", parse_json(json_data))
}
