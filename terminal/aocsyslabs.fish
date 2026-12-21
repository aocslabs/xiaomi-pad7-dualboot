# Project Aocsyslabs: interactive fish. Installed as /etc/fish/conf.d/aocsyslabs.fish; ~/.config/fish overrides it.
status is-interactive; or exit

# Ghost text comes from fish itself: history first, then commands, files and sub folders.
# Right arrow or End takes all of it, Ctrl+Right (or Alt+Right) one word or one folder.
set -g fish_color_autosuggestion 7D6A99
set -g fish_color_normal ECE4F5
set -g fish_color_command C264F4 --bold
set -g fish_color_keyword AE3DFB --bold
set -g fish_color_param ECE4F5
set -g fish_color_option D08CFF
set -g fish_color_quote 62E6A8
set -g fish_color_redirection 78D2FF
set -g fish_color_end FFCB6B
set -g fish_color_operator 78D2FF
set -g fish_color_escape FFCB6B
set -g fish_color_comment 7D6A99 --italics
set -g fish_color_error FF6B8B
set -g fish_color_valid_path --underline
set -g fish_color_selection --background=4B1E86
set -g fish_color_search_match --background=4B1E86
set -g fish_pager_color_progress ECE4F5 --background=4B1E86
set -g fish_pager_color_prefix C264F4 --bold
set -g fish_pager_color_completion ECE4F5
set -g fish_pager_color_description 8A6FB0
set -g fish_pager_color_selected_background --background=4B1E86
bind ctrl-right forward-word
bind ctrl-f accept-autosuggestion

# Finished prompts shrink to one line, so scrolling back stays readable
set -g fish_transient_prompt 1
function fish_prompt
    set -l ok $status
    if contains -- --final-rendering $argv
        set_color AE3DFB --bold; echo -n '❯ '; set_color normal
        return
    end
    set -l took $CMD_DURATION
    set_color 4B1E86; echo -n '╭─'
    # icons from Symbols Nerd Font, as in end-4's dots: a house at home, a folder elsewhere
    set -l where \uf07c; string match -q -- "$HOME*" $PWD; and set where \uf015
    set_color ECE4F5 --background=4B1E86 --bold; echo -n " $where "(prompt_pwd --full-length-dirs 2)' '; set_color normal
    set -l branch (command git branch --show-current 2>/dev/null)
    if test -n "$branch"
        set_color 18121E --background=AE3DFB --bold; echo -n " "\ue725" $branch"
        test -n "$(command git status --porcelain 2>/dev/null | head -1)"; and echo -n ' *'
        echo -n ' '; set_color normal
    end
    if set -q SSH_TTY; set_color 78D2FF; echo -n " $hostname"; end
    if test "$took" -gt 3000; set_color FFCB6B; echo -n " "\uf017" "(math -s0 $took / 1000)" dtk"; end
    if test $ok -ne 0; set_color FF6B8B; echo -n " "\uf00d" $ok"; end
    echo
    set_color 4B1E86; echo -n '╰─'
    if test $ok -eq 0; set_color AE3DFB --bold; else; set_color FF6B8B --bold; end
    echo -n '❯ '; set_color normal
end

function fish_greeting
    # a tiled window gets its real size only after the shell has started
    sleep 0.08
    set -l size (stty size 2>/dev/null | string split ' ')
    test "$size[1]" -ge 27 -a "$size[2]" -ge 90 2>/dev/null; and type -q fastfetch; and fastfetch
end

# cd: a mistyped folder goes to the closest one, also deep inside a path. `cd -` goes back.
functions -q cd; and functions -c cd __cd_fish
function cd --wraps cd --description 'cd, with typing mistakes corrected'
    if test (count $argv) -ne 1; or string match -q -- '-*' $argv[1]; or test -e $argv[1]
        __cd_fish $argv
        return
    end
    # fish also knows CDPATH; try it before guessing
    __cd_fish $argv 2>/dev/null; and return
    set -l to (uke-benahi dir $argv[1]); or set to (command zoxide query -- $argv[1] 2>/dev/null)
    if test -z "$to"
        __cd_fish $argv
        return
    end
    set_color 8A6FB0; echo "$argv[1] → "(set_color C264F4 --bold)"$to"(set_color normal)
    __cd_fish $to
end

# A mistyped command is never run by itself: the corrected line is put on the next prompt, Enter runs it.
function fish_command_not_found
    if string match -q '*/*' -- $argv[1]; and set -l to (uke-benahi dir $argv[1])
        cd $argv[1]
        return
    end
    set_color FF6B8B; echo "$argv[1]: tidak ada"; set_color normal
    set -l to (begin; builtin -n; functions -n | string split ', '; for d in $PATH; command ls $d 2>/dev/null; end; end | uke-benahi cmd $argv[1]); or return 127
    set -g __uke_perbaikan (string join ' ' -- $to (string escape -- $argv[2..]))
    set_color 8A6FB0; echo "Maksud Anda ini? Enter untuk menjalankan."; set_color normal
    return 127
end
function __uke_isi --on-event fish_prompt
    set -q __uke_perbaikan; or return
    commandline -r -- $__uke_perbaikan
    set -e __uke_perbaikan
end

type -q zoxide; and zoxide init fish --cmd z | source
if type -q eza
    set -gx EZA_COLORS 'di=1;38;2;194;100;244:ex=38;2;98;230;168:ln=38;2;120;210;255:da=38;2;138;111;176:uu=38;2;138;111;176:sn=38;2;208;140;255:sb=38;2;208;140;255'
    alias ls 'eza --group-directories-first'
    alias ll 'eza -l --group-directories-first --git --time-style=relative'
    alias la 'eza -la --group-directories-first --git --time-style=relative'
    alias tree 'eza --tree --level=3'
end
type -q bat; and alias cat 'bat -pp --theme=Dracula'
abbr -a .. 'cd ..'
abbr -a ... 'cd ../..'
abbr -a gs 'git status'
abbr -a pasang 'sudo dnf install'

# `rustyard install` goes through the scanner; everything else is passed on
test -d ~/.local/share/aocstore/bin; and fish_add_path -gP --move ~/.local/share/aocstore/bin   # Rustyard programs start in their cage
if type -q rustyard; and type -q uke-pindai
    function rustyard --wraps rustyard
        if contains -- "$argv[1]" install replace; uke-pindai pasang $argv[2..]; and aocstore rapikan
        else; command rustyard $argv; end
    end
end
