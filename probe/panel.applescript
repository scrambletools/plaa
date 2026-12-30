on run argv
    set found to {}
    set chosen to "no Photos row"
    tell application "System Events" to tell process (item 1 of argv)
        repeat with w in windows
            set end of found to "WINDOW " & (name of w as text)
            set everything to {}
            try
                set everything to entire contents of w
            end try
            repeat with e in everything
                try
                    if role of e is "AXRow" then
                        set label to ""
                        repeat with t in (static texts of UI element 1 of e)
                            set label to label & (value of t as text)
                        end repeat
                        set end of found to "ROW " & label
                        if label is "Photos" then
                            set selected of e to true
                            set chosen to "chose Photos"
                        end if
                    end if
                end try
            end repeat
        end repeat
    end tell
    set AppleScript's text item delimiters to linefeed
    return (found as text) & linefeed & chosen
end run
