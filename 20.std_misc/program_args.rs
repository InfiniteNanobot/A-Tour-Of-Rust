fn parse_args(args: impl IntoIterator<Item = String>) -> Result<(String, i32), String> {
    let mut args = args.into_iter();
    let command = args.next().ok_or_else(|| "missing command".to_owned())?;
    let value = args
        .next()
        .ok_or_else(|| "missing integer".to_owned())?
        .parse::<i32>()
        .map_err(|error| format!("invalid integer: {error}"))?;
    if args.next().is_some() {
        return Err("too many arguments".into());
    }
    Ok((command, value))
}

fn main() {
    let supplied: Vec<String> = std::env::args().skip(1).collect();
    let demo_args = vec!["increase".to_owned(), "41".to_owned()];
    let (command, value) = parse_args(if supplied.is_empty() {
        demo_args
    } else {
        supplied
    })
    .expect("usage: program <command> <integer>");
    let result = match command.as_str() {
        "increase" => value + 1,
        "decrease" => value - 1,
        other => panic!("unknown command: {other}"),
    };
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::parse_args;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn argument_parser_validates_required_values() {
        assert_eq!(
            parse_args(args(&["increase", "41"])),
            Ok(("increase".into(), 41))
        );
        assert!(parse_args(args(&["increase", "x"])).is_err());
        assert!(parse_args(args(&[])).is_err());
    }
}
