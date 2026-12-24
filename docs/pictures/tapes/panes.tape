# The recording "Panes", and its two stills.
# The runner docs/pictures/make.py puts the outputs, the settings and the colors before these
# lines. It also adds a hidden step that loads setup.sh, and that step starts the scene of the
# game about 1.5 seconds before the first line here.
# In the shell of the tape, `mu` is the built mu with the server of the run.

# The client attaches. The channel and the pages each go to a pane of their own.
Type "mu client" Sleep 400ms Enter
Wait+Screen@30s /Common Room/
Sleep 9s

# Arrange mode starts, and the key of its mark picks the pane of the pages.
Type "/arrange-start" Sleep 500ms Enter
Sleep 2s
Type "d"
Wait+Screen@10s /mark onto/
Sleep 2s
Screenshot arrange.png

# The pane of the pages goes below the main pane.
Type "b"
Sleep 1200ms
Type "j"
Sleep 2s

# The pane has a new mark there. Its key picks the pane again, and `<` makes it smaller.
Type "c"
Sleep 1s
Type@350ms "<<<<"
Sleep 2s

# Ctrl+S saves the layout, and the scene goes on in it.
Ctrl+S
Sleep 5s
Screenshot arranged.png
Sleep 1500ms
