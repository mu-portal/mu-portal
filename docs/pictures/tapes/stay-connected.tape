# The recording "Stay connected", and its four stills.
# The runner docs/pictures/make.py puts the outputs, the settings and the colors before these
# lines. It also adds a hidden step that loads setup.sh, and that step starts the scene of the
# game about 1.5 seconds before the first line here.
# In the shell of the tape, `mu` is the built mu with the server of the run.

# The client attaches, and the scene plays in three panes.
Type "mu client" Sleep 400ms Enter
Sleep 9s
Screenshot panes.png

# The player poses.
Type `:leans over the chart. "That is not our coast."`
Sleep 600ms
Enter
Sleep 2500ms

# The client quits, and the game goes on.
Ctrl+C
Sleep 700ms
Screenshot quit-hint.png
Ctrl+C
Sleep 6s

# The client attaches again and shows the lines that it missed. The recording ends here.
Type "mu client" Sleep 400ms Enter
Sleep 4s
Screenshot back.png
Sleep 2s
Hide

# The search finds the page. This part makes a still only.
Ctrl+F
Sleep 600ms
Type "lighthouse"
Sleep 2s
Screenshot search.png
