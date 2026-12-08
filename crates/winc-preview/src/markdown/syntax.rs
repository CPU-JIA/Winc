//! 解析时启用的语法扩展，以及维基链接的地址。

use std::iter::Peekable;

use pulldown_cmark::{Event, LinkType, OffsetIter, Options, Parser, Tag};

/// 维基链接 `[[名字]]` 的地址前缀，其后是名字（可以带 `#标题`）：按文件名查找，不是路径。
pub const WIKI: &str = "\u{1}wiki:";

/// 解析正文时启用的扩展：GFM 的表格、删除线、任务列表、提示块，以及脚注、公式和
/// 维基链接。
pub(super) fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM
        | Options::ENABLE_MATH
        | Options::ENABLE_WIKILINKS
}

/// 单独解析文件第一行开启的 YAML front matter，返回正文起点和元数据事件。
/// pulldown-cmark 的元数据选项对整段输入生效，因此只把起止围栏之间的前缀交给启用该选项的解析器。
pub(super) fn front_matter(text: &str) -> Option<(usize, Peekable<OffsetIter<'_>>)> {
    let (opening, rest) = text.strip_prefix("---")?.split_once('\n')?;
    if !opening.bytes().all(|b| b.is_ascii_whitespace())
        || rest.lines().next()?.trim_matches([' ', '\t']).is_empty()
    {
        return None;
    }

    let mut end = text.len() - rest.len();
    for line in rest.split_inclusive('\n') {
        end += line.len();
        if matches!(line.trim_end_matches([' ', '\r', '\n']), "---" | "...") {
            let mut events = Parser::new_ext(
                &text[..end],
                options() | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS,
            )
            .into_offset_iter()
            .peekable();
            return matches!(
                events.peek(),
                Some((Event::Start(Tag::MetadataBlock(_)), _))
            )
            .then_some((end, events));
        }
    }
    None
}

/// 返回 `kind` 类链接的地址：维基链接在 `dest` 之前加上 [`WIKI`]。
pub(super) fn link_url(kind: LinkType, dest: &str) -> String {
    match kind {
        LinkType::WikiLink { .. } => format!("{WIKI}{dest}"),
        _ => dest.to_owned(),
    }
}
