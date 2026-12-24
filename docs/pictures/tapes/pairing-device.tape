# The recording "Pair a device", the tape of the device, and its two stills.
# The runner docs/pictures/make.py puts the output, the settings and the colors before these
# lines. It starts this tape and the tape of the host at the same time.
# In the shell of the tape, `mu` is the built mu with the home directory of the device. The
# helper relay.py pastes the link of the host into `mu join`.

# The host gets time to show its link. The relay waits for the link in each case.
Sleep 3s
Type "mu join" Sleep 400ms Enter

# Both machines show the same code, and the host answers.
Wait+Screen@60s /the code is/
Sleep 3s
Screenshot pairing-code.png
Wait+Screen@30s /joined/

# The client of the device opens on the server of the host.
Sleep 2s
Type "mu" Sleep 400ms Enter
Wait+Screen@30s /Common Room/
Sleep 8s
Screenshot paired.png
Sleep 1500ms
