//! Shell configuration (bash, zsh, fish) and the Starship prompt.

use super::{Ctx, Files};
use crate::recipe::*;

pub fn generate(ctx: &Ctx, files: &mut Files) {
    let r = ctx.recipe;
    let starship = r.desktop.prompt == Prompt::Starship;
    let fetch = r.appearance.terminal.fetch_on_open && r.desktop.environment != Environment::None;
    let mut shells: Vec<Shell> = vec![r.desktop.shell];
    for u in &r.users {
        if let Some(s) = u.shell {
            if !shells.contains(&s) {
                shells.push(s);
            }
        }
    }
    for sh in shells {
        match sh {
            Shell::Zsh => files.home(".zshrc", zshrc(ctx, starship, fetch)),
            Shell::Bash => files.home(".bashrc", bashrc(ctx, starship, fetch)),
            Shell::Fish => files.home(".config/fish/config.fish", fish(ctx, starship, fetch)),
        }
    }
    if starship {
        files.home(".config/starship.toml", starship_toml(ctx));
    }
}

/// fastfetch on open, except in startup-scene terminals (they run their own command).
const FETCH_GUARD: &str = "[ -z \"$LF_NO_FETCH\" ] && command -v fastfetch >/dev/null && fastfetch\n";

const ALIASES: &str =
    "alias ls='ls --color=auto'\nalias ll='ls -lah'\nalias grep='grep --color=auto'\nalias ..='cd ..'\n";

fn zshrc(ctx: &Ctx, starship: bool, fetch: bool) -> String {
    let mut s = ctx.header("#");
    s.push_str("HISTFILE=~/.zsh_history\nHISTSIZE=10000\nSAVEHIST=10000\nsetopt share_history hist_ignore_dups autocd\nbindkey -e\n\nautoload -Uz compinit && compinit\nzstyle ':completion:*' menu select\n\n");
    s.push_str("for p in \\\n  /usr/share/zsh/plugins/zsh-autosuggestions/zsh-autosuggestions.zsh \\\n  /usr/share/zsh-autosuggestions/zsh-autosuggestions.zsh \\\n  /usr/share/zsh/plugins/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh \\\n  /usr/share/zsh-syntax-highlighting/zsh-syntax-highlighting.zsh; do\n  [ -r \"$p\" ] && source \"$p\"\ndone\n\n");
    s.push_str(ALIASES);
    s.push('\n');
    if starship {
        s.push_str("command -v starship >/dev/null && eval \"$(starship init zsh)\"\n");
    } else {
        s.push_str("PROMPT='%F{magenta}%n%f@%F{blue}%m%f %F{cyan}%~%f %# '\n");
    }
    if fetch {
        s.push_str(FETCH_GUARD);
    }
    s
}

fn bashrc(ctx: &Ctx, starship: bool, fetch: bool) -> String {
    let mut s = ctx.header("#");
    s.push_str("[[ $- != *i* ]] && return\n\nHISTSIZE=10000\nHISTCONTROL=ignoredups\nshopt -s histappend autocd 2>/dev/null\n[ -r /usr/share/bash-completion/bash_completion ] && . /usr/share/bash-completion/bash_completion\n\n");
    s.push_str(ALIASES);
    s.push('\n');
    if starship {
        s.push_str("command -v starship >/dev/null && eval \"$(starship init bash)\"\n");
    } else {
        s.push_str(
            "PS1='\\[\\e[35m\\]\\u\\[\\e[0m\\]@\\[\\e[34m\\]\\h\\[\\e[0m\\] \\[\\e[36m\\]\\w\\[\\e[0m\\] \\$ '\n",
        );
    }
    if fetch {
        s.push_str(FETCH_GUARD);
    }
    s
}

fn fish(ctx: &Ctx, starship: bool, fetch: bool) -> String {
    let mut s = ctx.header("#");
    s.push_str("set -g fish_greeting\n\nif status is-interactive\n");
    s.push_str("    alias ll 'ls -lah'\n");
    if starship {
        s.push_str("    command -q starship; and starship init fish | source\n");
    }
    if fetch {
        s.push_str("    if test -z \"$LF_NO_FETCH\"; and command -q fastfetch\n        fastfetch\n    end\n");
    }
    s.push_str("end\n");
    s
}

fn starship_toml(ctx: &Ctx) -> String {
    let (bg, surface, fg, accent, accent2) =
        (ctx.bg().hex(), ctx.surface().hex(), ctx.fg().hex(), ctx.accent().hex(), ctx.accent2().hex());
    let os = match ctx.distro {
        Distro::Arch => "\u{f303}",
        Distro::Debian => "\u{f306}",
        Distro::Ubuntu => "\u{f31b}",
        Distro::Fedora => "\u{f30a}",
    };
    format!(
        r#"{header}
"$schema" = "https://starship.rs/config-schema.json"
add_newline = true
format = """
[](fg:{accent})[ {os} ](bg:{accent} fg:{bg})[](fg:{accent} bg:{surface})$directory[](fg:{surface} bg:{accent2})$git_branch$git_status[](fg:{accent2})$fill$cmd_duration$time
$character"""

[fill]
symbol = " "

[directory]
style = "bg:{surface} fg:{fg}"
format = "[ $path ]($style)"
truncation_length = 3
truncation_symbol = "…/"

[git_branch]
symbol = ""
style = "bg:{accent2} fg:{bg}"
format = "[ $symbol $branch ]($style)"

[git_status]
style = "bg:{accent2} fg:{bg}"
format = "[$all_status$ahead_behind ]($style)"

[cmd_duration]
min_time = 2000
format = "[ $duration ](fg:{accent2})"

[time]
disabled = false
time_format = "%H:%M"
format = "[ $time](fg:{fg})"

[character]
success_symbol = "[❯](bold fg:{accent})"
error_symbol = "[❯](bold fg:{urgent})"
"#,
        header = ctx.header("#").trim(),
        urgent = ctx.urgent().hex(),
    )
}
