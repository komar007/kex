/// Parse command-line arguments to ssh and split them to extract the (remote) *command*.
///
/// Returns (`opts`, `raw_destination`, `command`), where:
/// - `opts` - all valid and invalid ssh options and their arguments, including *destination*, if
///   present, unless it appears after a `--` separator (the `--` separator not included),
/// - `raw_destination` - the *destination* iff it appears after a `--` separator,
/// - `command` - all remaining arguments without the `--` separator - the remote *command* and its
///   *argument*s.
pub fn parse<'a>(args: &'a [&'a str]) -> (&'a [&'a str], Option<&'a str>, &'a [&'a str]) {
    const TAKES_ARG: fn(char) -> bool = |c| "BbcDEeFIiJLlmOoPpQRSWw".contains(c);

    let mut dest_in_parsed = false;
    let mut consume_next = false;
    (0..)
        .map_while(|i| args.split_at_checked(i))
        .find_map(|(parsed, unparsed)| {
            if consume_next {
                consume_next = false;
                return None;
            }
            let (current_arg, rest) = unparsed.split_first()?;
            if *current_arg == "--" {
                return Some(if dest_in_parsed {
                    (parsed, None, rest)
                } else if let Some((dest, cmd)) = rest.split_first() {
                    (parsed, Some(*dest), cmd)
                } else {
                    (parsed, None, &[] as _)
                });
            } else if let Some(opts) = current_arg.strip_prefix("-") {
                if let Some(p) = opts.find(TAKES_ARG)
                    && p == opts.len() - 1
                {
                    consume_next = true;
                    return None;
                } else if !opts.is_empty() {
                    return None;
                }
            }

            if !dest_in_parsed {
                dest_in_parsed = true;
                None
            } else {
                Some((parsed, None, unparsed))
            }
        })
        .unwrap_or((args, None, &[]))
}
