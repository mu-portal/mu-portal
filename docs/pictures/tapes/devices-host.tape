# The recording "Two devices", the tape of the host, and its still.
# The runner docs/pictures/make.py puts the output, the settings and the colors before these
# lines. It pairs the device before the tapes, and it starts this tape and the tape of the
# device at the same time.
# In the shell of the tape, `mu` is the built mu with the server of the run.

# The client of the host attaches, and the scene plays on both machines.
Type "mu client" Sleep 400ms Enter
Wait+Screen@30s /Common Room/

# The device poses, and the pose shows here too.
Wait+Screen@60s /Aria leans/
Sleep 4s

# The host says a line, and the device shows it.
Type `"Then somebody on the quay knows who put out the lamp.`
Sleep 600ms
Enter
Wait+Screen@15s /You say/
Sleep 3s
Screenshot devices.png
Sleep 2s
