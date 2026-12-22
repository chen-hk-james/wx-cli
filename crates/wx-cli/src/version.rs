use std::sync::OnceLock;

/// 构建标识：短 commit sha，工作区有未提交改动时追加 `-dirty`。
///
/// 供安装脚本与 App 做机器比对用——只有 sha 不够，脏树时两个不同二进制会报出
/// 同一串字符，分不清「磁盘上的新二进制」和「还在跑的老进程」。
pub(crate) fn build_id() -> &'static str {
    static BUILD_ID: OnceLock<String> = OnceLock::new();
    BUILD_ID
        .get_or_init(|| {
            let sha = option_env!("VERGEN_GIT_SHA").unwrap_or("unknown");
            let short = if sha.len() >= 7 { &sha[..7] } else { sha };
            let dirty = option_env!("VERGEN_GIT_DIRTY") == Some("1");
            format!("{}{}", short, if dirty { "-dirty" } else { "" })
        })
        .as_str()
}

pub(crate) fn cli_version_long() -> &'static str {
    static CLI_VERSION: OnceLock<String> = OnceLock::new();
    CLI_VERSION
        .get_or_init(|| {
            let version = env!("CARGO_PKG_VERSION");
            let date = option_env!("VERGEN_BUILD_DATE").unwrap_or("unknown");
            let build = build_id();
            format!("{version} ({build} {date})")
        })
        .as_str()
}

pub(crate) fn cli_version_string() -> String {
    cli_version_long().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_id_matches_the_version_string() {
        assert!(cli_version_long().contains(build_id()));
    }

    #[test]
    fn build_id_is_short_sha_with_optional_dirty_suffix() {
        let id = build_id();
        let core = id.trim_end_matches("-dirty");
        assert!(
            core == "unknown" || (core.len() == 7 && core.chars().all(|c| c.is_ascii_hexdigit())),
            "build_id 应为 7 位短 sha（或 unknown），实际 {id}"
        );
    }
}