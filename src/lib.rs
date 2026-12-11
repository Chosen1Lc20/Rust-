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
    vector
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut vector = Vec::new();
    for line in contents.lines() {
        let query_lowercase = &query.to_lowercase();
        if line.to_lowercase().contains(query_lowercase) {
            vector.push(line);
            println!("the concrete content is {}", line)
        }
    }
    vector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }
}
