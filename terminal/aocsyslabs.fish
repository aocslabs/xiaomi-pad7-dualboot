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
# Icons from Symbols Nerd Font, as in end-4's dots (written anew for this prompt, in our colours)
function __aoc_ikon_folder
    set -l name (path basename -- $PWD)
    if test "$PWD" = "$HOME"; echo \uf015; return; end
    switch (string lower -- $name)
        case desktop; echo \uf108
        case documents dokumen; echo \uf15c
        case downloads unduhan; echo \uf019
        case music musik; echo \uf001
        case pictures gambar; echo \uf03e
        case videos video; echo \uf03d
        case github; echo \uf09b
        case proyek projects code src; echo \uf121
        case '*'; echo \uf07c
    end
end
function __aoc_ikon_proyek
    # the language of the project the shell is in, if it shows
    set -l out
    test -e Cargo.toml; and set -a out \ue7a8
    test -e pyproject.toml -o -e requirements.txt -o -e setup.py; and set -a out \ue73c
    test -e package.json; and set -a out \ue718
    test -e go.mod; and set -a out \ue626
    test -e CMakeLists.txt -o -e Makefile; and set -a out \ue61e
    string join ' ' -- $out
end
function fish_prompt
    set -l ok $status
    if contains -- --final-rendering $argv
        set_color AE3DFB --bold; echo -n '❯ '; set_color normal
        return
    end
    set -l took $CMD_DURATION
    set_color 4B1E86; echo -n '╭─'
    # who
    set_color ECE4F5 --background=2E164E; echo -n " "\uf007" $USER "
    if set -q SSH_TTY; echo -n \uf108" $hostname "; end
    # where: an icon for the folder, a lock when it cannot be written
    set_color ECE4F5 --background=4B1E86 --bold; echo -n " "(__aoc_ikon_folder)" "(prompt_pwd --full-length-dirs 2)
    test -w . ; or echo -n " "\uf023
    echo -n ' '; set_color normal
    # git: branch, then what changed
    set -l branch (command git branch --show-current 2>/dev/null)
    if test -n "$branch"
        set -l st (command git status --porcelain=v1 --branch 2>/dev/null)
        set_color 18121E --background=AE3DFB --bold; echo -n " "\ue725" $branch"
        set -l staged (string match -r '^[MADRC]' -- $st | count)
        set -l changed (string match -r '^.[MD]' -- $st | count)
        set -l new (string match -r '^\?\?' -- $st | count)
        test $staged -gt 0; and echo -n " "\uf067"$staged"
        test $changed -gt 0; and echo -n " "\uf040"$changed"
        test $new -gt 0; and echo -n " "\uf128"$new"
        string match -qr 'ahead \d+' -- $st[1]; and echo -n " "\uf062(string match -r 'ahead (\d+)' -- $st[1])[2]
        string match -qr 'behind \d+' -- $st[1]; and echo -n " "\uf063(string match -r 'behind (\d+)' -- $st[1])[2]
        echo -n ' '; set_color normal
    end
    # the project's language, how long the last command took, and whether it failed
    set -l lang (__aoc_ikon_proyek)
    if test -n "$lang"; set_color 78D2FF; echo -n " $lang"; end
    if test "$took" -gt 1000; set_color FFCB6B; echo -n " "\uf252" "(math -s1 $took / 1000)" dtk"; end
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
# Grey suggestions from the first day: fish suggests from history, so a new user starts with
# the everyday commands in it, once. The last one added wins, so typing l suggests ls.
if status is-interactive; and not test -e ~/.local/share/aocsyslabs/riwayat-1
    for c in 'sudo dnf upgrade' 'sudo dnf install ' 'dnf search ' 'git log --oneline' 'git pull' 'git push' \
            'git commit -m ""' 'git add .' 'git diff' 'git status' 'cargo run' 'cargo build --release' \
            'python3 ' 'nano ' 'mkdir -p ' 'cp -r ' 'mv ' 'rm -r ' 'cat ' 'grep -rn ' 'tree' 'fastfetch' \
            'btop' 'df -h' 'free -h' 'ip a' \
            (for d in DOWNLOAD DOCUMENTS; string replace -- $HOME 'cd ~' (xdg-user-dir $d 2>/dev/null); end) \
            'cd ..' 'la' 'll' 'ls'
        history append -- $c
    end
    mkdir -p ~/.local/share/aocsyslabs; touch ~/.local/share/aocsyslabs/riwayat-1
end

# Tab: when nothing matches the word being typed, it is a typing mistake; put the closest
# existing file or folder in its place, then complete as usual.
function __uke_tab
    set -l tok (commandline -ct)
    set -l before (commandline -cpo)
    if test (count $before) -gt 0; and test -n "$tok"; and not string match -q -- '-*' $tok
        and test (count (complete -C (commandline -cp))) -eq 0
        set -l path (string replace -r '^~' $HOME -- $tok)
        set -l to (uke-benahi path $path); or set to (uke-benahi dir (path dirname -- $path))/(path basename -- $path)
        test -n "$to"; and test "$to" != "$path"; and test -e "$to" -o -d (path dirname -- $to)
        and commandline -t -- (string replace -r "^$HOME" '~' -- $to | string escape --no-quoted)
    end
    commandline -f complete
end
bind tab __uke_tab

# cp and mv: a source or a destination folder that does not exist is a typing mistake;
# go to the closest one, and say so. A new name in a folder that exists is left alone.
function __uke_salin
    set -l cmd $argv[1]; set -e argv[1]
    set -l opts; set -l names
    for a in $argv
        if string match -q -- '-*' $a; set -a opts $a; else; set -a names $a; end
    end
    if test (count $names) -lt 2; command $cmd $argv; return; end
    for i in (seq (count $names))
        set -l n $names[$i]
        test -e "$n"; and continue
        set -l to
        if test $i -lt (count $names)
            set to (uke-benahi path $n)
        else if string match -q -- '*/' $n; or test (count $names) -gt 2
            set to (uke-benahi dir $n)
        else if not test -d (path dirname -- $n)
            set to (uke-benahi dir (path dirname -- $n)); and set to $to/(path basename -- $n)
        end
        test -n "$to"; or continue
        set_color 8A6FB0; echo "$n → "(set_color C264F4 --bold)"$to"(set_color normal)
        set names[$i] $to
    end
    command $cmd $opts -- $names
end
function cp --wraps cp; __uke_salin cp $argv; end
function mv --wraps mv; __uke_salin mv $argv; end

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
# Colours of what commands print: one palette, many hues. Files by kind: code cyan, config yellow,
# text white, documents lilac, pictures pink, sound and video green, archives orange.
set -gx LS_COLORS 'di=1;38;2;194;100;244:ex=1;38;2;98;230;168:ln=38;2;120;210;255:or=38;2;255;107;139:*.rs=38;2;120;210;255:*.py=38;2;120;210;255:*.js=38;2;120;210;255:*.ts=38;2;120;210;255:*.tsx=38;2;120;210;255:*.jsx=38;2;120;210;255:*.go=38;2;120;210;255:*.c=38;2;120;210;255:*.h=38;2;120;210;255:*.cpp=38;2;120;210;255:*.hpp=38;2;120;210;255:*.cc=38;2;120;210;255:*.java=38;2;120;210;255:*.kt=38;2;120;210;255:*.swift=38;2;120;210;255:*.rb=38;2;120;210;255:*.php=38;2;120;210;255:*.lua=38;2;120;210;255:*.sh=38;2;120;210;255:*.bash=38;2;120;210;255:*.fish=38;2;120;210;255:*.zsh=38;2;120;210;255:*.zig=38;2;120;210;255:*.nim=38;2;120;210;255:*.dart=38;2;120;210;255:*.sql=38;2;120;210;255:*.html=38;2;120;210;255:*.css=38;2;120;210;255:*.scss=38;2;120;210;255:*.vue=38;2;120;210;255:*.svelte=38;2;120;210;255:*.toml=38;2;255;203;107:*.json=38;2;255;203;107:*.jsonc=38;2;255;203;107:*.yaml=38;2;255;203;107:*.yml=38;2;255;203;107:*.ini=38;2;255;203;107:*.conf=38;2;255;203;107:*.cfg=38;2;255;203;107:*.env=38;2;255;203;107:*.lock=38;2;255;203;107:*.xml=38;2;255;203;107:*.desktop=38;2;255;203;107:*.service=38;2;255;203;107:*.md=38;2;236;228;245:*.txt=38;2;236;228;245:*.rst=38;2;236;228;245:*.org=38;2;236;228;245:*.tex=38;2;236;228;245:*.csv=38;2;236;228;245:*.log=38;2;236;228;245:*.png=38;2;255;107;139:*.jpg=38;2;255;107;139:*.jpeg=38;2;255;107;139:*.gif=38;2;255;107;139:*.webp=38;2;255;107;139:*.svg=38;2;255;107;139:*.bmp=38;2;255;107;139:*.ico=38;2;255;107;139:*.heic=38;2;255;107;139:*.avif=38;2;255;107;139:*.mp3=38;2;98;230;168:*.flac=38;2;98;230;168:*.ogg=38;2;98;230;168:*.wav=38;2;98;230;168:*.opus=38;2;98;230;168:*.m4a=38;2;98;230;168:*.mp4=38;2;98;230;168:*.mkv=38;2;98;230;168:*.webm=38;2;98;230;168:*.mov=38;2;98;230;168:*.avi=38;2;98;230;168:*.zip=38;2;255;159;90:*.tar=38;2;255;159;90:*.gz=38;2;255;159;90:*.xz=38;2;255;159;90:*.zst=38;2;255;159;90:*.bz2=38;2;255;159;90:*.7z=38;2;255;159;90:*.rar=38;2;255;159;90:*.rpm=38;2;255;159;90:*.deb=38;2;255;159;90:*.appimage=38;2;255;159;90:*.iso=38;2;255;159;90:*.img=38;2;255;159;90:*.pdf=38;2;208;140;255:*.epub=38;2;208;140;255:*.doc=38;2;208;140;255:*.docx=38;2;208;140;255:*.odt=38;2;208;140;255:*.ods=38;2;208;140;255:*.xls=38;2;208;140;255:*.xlsx=38;2;208;140;255:*.ppt=38;2;208;140;255:*.pptx=38;2;208;140;255'
if type -q eza
    set -gx EZA_COLORS 'di=1;38;2;194;100;244:ex=1;38;2;98;230;168:ln=38;2;120;210;255:or=38;2;255;107;139:fi=38;2;236;228;245:da=38;2;138;111;176:uu=38;2;208;140;255:gu=38;2;138;111;176:un=38;2;255;203;107:sn=38;2;208;140;255:sb=38;2;138;111;176:ur=38;2;255;203;107:uw=38;2;255;107;139:ux=38;2;98;230;168:ue=38;2;98;230;168:gr=38;2;255;203;107:gw=38;2;255;107;139:gx=38;2;98;230;168:tr=38;2;255;203;107:tw=38;2;255;107;139:tx=38;2;98;230;168:ga=38;2;98;230;168:gm=38;2;255;203;107:gd=38;2;255;107;139:gv=38;2;208;140;255:gt=38;2;120;210;255:*.rs=38;2;120;210;255:*.py=38;2;120;210;255:*.js=38;2;120;210;255:*.ts=38;2;120;210;255:*.tsx=38;2;120;210;255:*.jsx=38;2;120;210;255:*.go=38;2;120;210;255:*.c=38;2;120;210;255:*.h=38;2;120;210;255:*.cpp=38;2;120;210;255:*.hpp=38;2;120;210;255:*.cc=38;2;120;210;255:*.java=38;2;120;210;255:*.kt=38;2;120;210;255:*.swift=38;2;120;210;255:*.rb=38;2;120;210;255:*.php=38;2;120;210;255:*.lua=38;2;120;210;255:*.sh=38;2;120;210;255:*.bash=38;2;120;210;255:*.fish=38;2;120;210;255:*.zsh=38;2;120;210;255:*.zig=38;2;120;210;255:*.nim=38;2;120;210;255:*.dart=38;2;120;210;255:*.sql=38;2;120;210;255:*.html=38;2;120;210;255:*.css=38;2;120;210;255:*.scss=38;2;120;210;255:*.vue=38;2;120;210;255:*.svelte=38;2;120;210;255:*.toml=38;2;255;203;107:*.json=38;2;255;203;107:*.jsonc=38;2;255;203;107:*.yaml=38;2;255;203;107:*.yml=38;2;255;203;107:*.ini=38;2;255;203;107:*.conf=38;2;255;203;107:*.cfg=38;2;255;203;107:*.env=38;2;255;203;107:*.lock=38;2;255;203;107:*.xml=38;2;255;203;107:*.desktop=38;2;255;203;107:*.service=38;2;255;203;107:*.md=38;2;236;228;245:*.txt=38;2;236;228;245:*.rst=38;2;236;228;245:*.org=38;2;236;228;245:*.tex=38;2;236;228;245:*.csv=38;2;236;228;245:*.log=38;2;236;228;245:*.png=38;2;255;107;139:*.jpg=38;2;255;107;139:*.jpeg=38;2;255;107;139:*.gif=38;2;255;107;139:*.webp=38;2;255;107;139:*.svg=38;2;255;107;139:*.bmp=38;2;255;107;139:*.ico=38;2;255;107;139:*.heic=38;2;255;107;139:*.avif=38;2;255;107;139:*.mp3=38;2;98;230;168:*.flac=38;2;98;230;168:*.ogg=38;2;98;230;168:*.wav=38;2;98;230;168:*.opus=38;2;98;230;168:*.m4a=38;2;98;230;168:*.mp4=38;2;98;230;168:*.mkv=38;2;98;230;168:*.webm=38;2;98;230;168:*.mov=38;2;98;230;168:*.avi=38;2;98;230;168:*.zip=38;2;255;159;90:*.tar=38;2;255;159;90:*.gz=38;2;255;159;90:*.xz=38;2;255;159;90:*.zst=38;2;255;159;90:*.bz2=38;2;255;159;90:*.7z=38;2;255;159;90:*.rar=38;2;255;159;90:*.rpm=38;2;255;159;90:*.deb=38;2;255;159;90:*.appimage=38;2;255;159;90:*.iso=38;2;255;159;90:*.img=38;2;255;159;90:*.pdf=38;2;208;140;255:*.epub=38;2;208;140;255:*.doc=38;2;208;140;255:*.docx=38;2;208;140;255:*.odt=38;2;208;140;255:*.ods=38;2;208;140;255:*.xls=38;2;208;140;255:*.xlsx=38;2;208;140;255:*.ppt=38;2;208;140;255:*.pptx=38;2;208;140;255'
    alias ls 'eza --group-directories-first --icons=auto'
    alias ll 'eza -l --group-directories-first --icons=auto --git --time-style=relative'
    alias la 'eza -la --group-directories-first --icons=auto --git --time-style=relative'
    alias tree 'eza --tree --level=3 --icons=auto'
end
# matches pink, file names cyan, line numbers yellow
set -gx GREP_COLORS 'mt=1;38;2;255;107;139:fn=38;2;120;210;255:ln=38;2;255;203;107:se=38;2;138;111;176'
alias grep 'grep --color=auto'
alias diff 'diff --color=auto'
alias ip 'ip -color=auto'
# manual pages in colour, through bat
if type -q bat
    set -gx MANPAGER "sh -c 'col -bx | bat -l man -p --theme=Dracula'"
    set -gx MANROFFOPT -c
end
# the completion menu (Tab)
set -g fish_pager_color_prefix C264F4 --bold
set -g fish_pager_color_completion ECE4F5
set -g fish_pager_color_description 8A6FB0 --italics
set -g fish_pager_color_progress 18121E --background=AE3DFB
set -g fish_pager_color_selected_background --background=4B1E86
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
