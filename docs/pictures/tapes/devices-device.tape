# The recording "Two devices", the tape of the device, and its still.
# The runner docs/pictures/make.py puts the output, the settings and the colors before these
# lines. It pairs the device before the tapes, and it starts this tape and the tape of the
# host at the same time.
# In the shell of the tape, `mu` is the built mu with the home directory of the device.

# The client of the device opens on the server of the host.
Type "mu" Sleep 400ms Enter
Wait+Screen@30s /Common Room/
Sleep 7s

# The device poses, and the host shows the pose too.
Type `:leans over the chart. "That is not our coast."`
Sleep 600ms
Enter

# The host says a line, and it shows here.
Wait+Screen@60s /You say/
Sleep 3s
Screenshot devices.png
Sleep 2s
