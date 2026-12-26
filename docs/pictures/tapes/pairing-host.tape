# The recording "Pair a device", the tape of the host, and its two stills.
# The runner docs/pictures/make.py puts the output, the settings and the colors before these
# lines. It starts this tape and the tape of the device at the same time.
# In the shell of the tape, `mu` is the built mu with the server of the run.

# The host shows the link and its QR code.
Type "mu pair" Sleep 400ms Enter

# The device asks to pair, and both machines show the same code.
Wait+Screen@60s /asks to pair/
Sleep 3s
Screenshot pairing-code.png
Type "y" Sleep 400ms Enter
Wait+Screen@30s /is paired/

# The device starts its client. Then the host lists its devices.
Sleep 7s
Type "mu device list" Sleep 400ms Enter
Wait+Screen@15s /  attached/
Sleep 2s
Screenshot paired.png
Sleep 1500ms
