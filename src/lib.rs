// 遍历内容的每一行文本。
// 查看这一行是否包含要搜索的字符串。
// 如果有，将这一行加入列表返回值中。
// 如果没有，什么也不做。
// 返回匹配到的结果列表。
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut vector = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            vector.push(line);
        }
    }
    println!("the contrect content is {}", vector.join("\n"));
    vector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }
}
