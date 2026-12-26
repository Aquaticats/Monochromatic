# "secret init fish" prints this, and fish reads it when a terminal opens.
# Everything that begins with __secret_ is only for this file.

# The right command, whatever PATH says.
function secret --description 'Keep secrets and give programs stand-ins instead'
    /usr/local/bin/secret $argv
end

function __secret_put --description 'Set a variable in this terminal and keep what it was before'
    if set --query --global $argv[1]
        set --global --export __secret_before_$argv[1] $$argv[1]
    end
    set --global --export $argv[1] $argv[2]
    # A terminal that is opened from this one has to know which variables are not its own.
    set --append --global --export __secret_names $argv[1]
end

function __secret_program --description 'Let a program that needs "secret run" be typed as usual'
    set --local place $argv[1]
    set --local name (path basename -- $place)
    # A function that somebody made for this program stays as it is.
    if functions --query -- $name
        return
    end
    set --append --global __secret_programs $name
    function $name --inherit-variable place
        /usr/local/bin/secret run $place $argv
    end
end

function __secret_take_back --description 'Put everything back as it was'
    for name in (string split --no-empty ' ' -- $__secret_names)
        set --erase --global $name
        set --local before __secret_before_$name
        if set --query $before
            set --global --export $name $$before
            set --erase --global $before
        end
    end
    for name in $__secret_programs
        functions --erase -- $name
    end
    set --erase --global __secret_names
    set --erase --global __secret_programs
    set --erase --global __secret_by_folder
end

# This runs before each command. While nothing has changed it starts no program.
function __secret_renew --on-event fish_preexec --description 'Get stand-ins again when the rules have changed'
    set --local now (path mtime -- /usr/local/bin/secret ~/.config/secret/rules.jsonc)
    if set --query __secret_by_folder
        set --append now $PWD
    end
    if test "$now" = "$__secret_known"
        return
    end
    __secret_take_back
    # After an uninstallation nothing is left to ask, and the terminal is an ordinary one again.
    if test -x /usr/local/bin/secret
        /usr/local/bin/secret init fish --for $fish_pid | source
    end
    if set --query __secret_by_folder; and not contains -- $PWD $now
        set --append now $PWD
    end
    set --global __secret_known $now
end

# This makes "cd project; and program" right as well.
function __secret_moved --on-variable PWD --description 'Get stand-ins again in another folder'
    if set --query __secret_by_folder
        __secret_renew
    end
end

# These belong to the terminal that this one was opened from.
if set --query __secret_names
    __secret_take_back
end

# The service may have to start. It does so while the first command is being typed.
/usr/local/bin/secret status </dev/null >/dev/null 2>/dev/null &
disown 2>/dev/null

complete --command secret --no-files
complete --command secret --condition '__fish_seen_subcommand_from set show remove get' --arguments '(/usr/local/bin/secret list 2>/dev/null | string match --regex --groups-only "^([A-Za-z0-9_]+)  ")'
complete --command secret --condition '__fish_seen_subcommand_from run' --arguments '(__fish_complete_subcommand --fcs-skip=2)'
