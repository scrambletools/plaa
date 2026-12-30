on run
    tell application "System Events" to tell process "plaa"
        repeat with w in windows
            repeat with e in entire contents of w
                try
                    if role of e is "AXRow" and (value of static text 1 of UI element 1 of e) is "Photos" then
                        set selected of e to true
                        return "chose Photos"
                    end if
                end try
            end repeat
        end repeat
    end tell
    return "no Photos row"
end run
