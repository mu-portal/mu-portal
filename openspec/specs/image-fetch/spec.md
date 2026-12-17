# image-fetch Specification

## Purpose

Gives each client the pictures that the lines of a game name, through one fetch of the server that an untrusted URL cannot turn against the player or the network of the player.

## Requirements

### Requirement: An event names the pictures of its line
WHERE a world has `images.mode = "fetch"`, the server SHALL name in the event of a line from the game the URL of each picture in the visible text, in the order of the text. A picture is an `https` URL with no user name, no password and no port but 443, and its path SHALL end in `.png`, `.jpg`, `.jpeg`, `.gif` or `.webp`, in any case. The text of the event SHALL NOT change.

#### Scenario: A URL in a line
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends `Image: https://example.com/aria.jpg`
- **THEN** the event has that text, and it names the picture `https://example.com/aria.jpg`

#### Scenario: Punctuation around a URL
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends `(see https://example.com/a.png), or <https://example.com/b.GIF?size=2>.`
- **THEN** the event names `https://example.com/a.png` and `https://example.com/b.GIF?size=2`

#### Scenario: A color inside a URL
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends `https://example.com/` ESC `[31maria.png` ESC `[0m`
- **THEN** the event names `https://example.com/aria.png`

#### Scenario: URLs that are no pictures
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends one line for each of `http://example.com/a.png`, `https://example.com/a`, `https://example.com/?f=a.png`, `https://u:p@example.com/a.png`, `https://example.com:8443/a.png` and `example.com/a.png`
- **THEN** no event names a picture

#### Scenario: The setting is off
- **GIVEN** a world with `images.mode = "off"`
- **WHEN** the game sends `https://example.com/aria.png`
- **THEN** the event names no picture

#### Scenario: A line that the player sent
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** a client sends `say https://example.com/aria.png`
- **THEN** the event of the sent line names no picture

#### Scenario: A row of the hidden list of players
- **GIVEN** a world with `images.mode = "fetch"` whose server reads the list of the players
- **WHEN** a row of that list holds `https://example.com/aria.png`
- **THEN** the event of that row names no picture

#### Scenario: A replay after a change of the setting
- **GIVEN** the journal holds the line `https://example.com/aria.png` from a time with `images.mode = "off"`
- **WHEN** the user sets `images.mode = "fetch"`, runs `mu config reload`, and a client reads the journal from its start
- **THEN** the event of the line names the picture

### Requirement: The pictures of one line have a limit
The server SHALL name at most 4 pictures for one line, each one time. It SHALL look only at the first 8 KiB of the visible text, and it SHALL leave out a URL of more than 2048 bytes.

#### Scenario: Five URLs
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends a line with five different URLs of pictures
- **THEN** the event names the first four

#### Scenario: The same URL two times
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends a line that holds one URL of a picture two times
- **THEN** the event names it one time

#### Scenario: A long URL
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends a URL of a picture with 2049 bytes
- **THEN** the event names no picture

#### Scenario: A URL after 8 KiB
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends 8192 letters, a space and `https://example.com/a.png`
- **THEN** the event names no picture

#### Scenario: A URL over the end of the 8 KiB
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends a line where the 8 KiB end directly after `.png` in `https://example.com/a.png/x`
- **THEN** the event names no picture

#### Scenario: The longest URL
- **GIVEN** a world with `images.mode = "fetch"`
- **WHEN** the game sends a URL of a picture with 2048 bytes and the port `:443`
- **THEN** the event names it

### Requirement: A client gets a picture by the event that names it
WHEN a client calls `GetImage` with the number of an event and a URL that the event names, the server SHALL answer with the picture as a PNG, its width and height in pixels, and its content id. The content id SHALL be the SHA-256 of the PNG as lowercase hex. The server SHALL fetch no URL that the event does not name. WHEN the server stops, it SHALL end each call that still waits for a picture with `unavailable`.

#### Scenario: A stop during a fetch
- **GIVEN** a call waits for a host that accepts the request and never answers
- **WHEN** the server stops
- **THEN** the call ends with `unavailable` in less than 5 seconds

#### Scenario: A picture
- **GIVEN** an event names a URL whose host serves a JPEG of 300 by 200 pixels
- **WHEN** a client calls `GetImage` for it
- **THEN** the answer holds a PNG of 300 by 200 pixels, that width and height, and the SHA-256 of the PNG

#### Scenario: A URL that the event does not name
- **GIVEN** an event that names `https://example.com/a.png`
- **WHEN** a client calls `GetImage` for that event and `https://example.com/b.png`
- **THEN** the call fails with `not_found`, and no host gets a request

#### Scenario: An event that the journal does not hold
- **WHEN** a client calls `GetImage` with a number past the last event
- **THEN** the call fails with `not_found`

#### Scenario: An event that the journal dropped
- **GIVEN** a journal that dropped its first events, and whose oldest event names `https://example.com/a.png`
- **WHEN** a client calls `GetImage` with the number of a dropped event and that URL
- **THEN** the call fails with `not_found`, and no host gets a request

#### Scenario: A URL of a line that names no picture
- **GIVEN** a line that the player sent and a row of the hidden list, which both hold `https://example.com/a.png`
- **WHEN** a client calls `GetImage` for each of the two events and that URL
- **THEN** each call fails with `not_found`, and no host gets a request

#### Scenario: The setting went off after the event
- **GIVEN** a client holds an event that names a picture
- **WHEN** the user sets `images.mode = "off"`, runs `mu config reload`, and the client calls `GetImage` for it
- **THEN** the call fails with `failed_precondition`, its message names `images.mode`, and no host gets a request

### Requirement: The server fetches only on a request of a client
The server SHALL contact the host of a picture only for a call of `GetImage`.

#### Scenario: A line with no request
- **GIVEN** a world with `images.mode = "fetch"` and a client that reads the events
- **WHEN** the game sends the URL of a picture, and the client makes no call
- **THEN** the host of the picture gets no connection

### Requirement: A fetch reaches only a public address
IF an address of the host is private, loopback, link-local, shared, multicast or reserved, THEN the server SHALL NOT connect to it. This SHALL hold for an address in the URL, an address from DNS, each target of a redirect, and an IPv6 address that holds such an IPv4 address. The server SHALL connect only to an address that it checked, and it SHALL use no proxy.

#### Scenario: A local address in the URL
- **GIVEN** the `mu` binary, and an event that names `https://127.0.0.1/a.png`
- **WHEN** a client calls `GetImage` for it
- **THEN** the answer is a failure that says that the address is not public

#### Scenario: Each kind of address
- **GIVEN** the rules of the released server
- **WHEN** the server checks URLs with the hosts `10.0.0.1`, `172.16.0.1`, `192.168.1.1`, `127.0.0.1`, `169.254.169.254`, `100.64.0.1`, `198.18.0.1`, `0.0.0.0`, `224.0.0.1`, `240.0.0.1`, `255.255.255.255`, `192.0.2.1`, `198.51.100.1`, `203.0.113.1`, `168.63.129.16`, `192.88.99.1`, `[::1]`, `[fc00::1]`, `[fe80::1]`, `[2001:db8::1]`, `[2001:2::1]`, `[100::1]`, `[3fff::1]`, `[5f00::1]`, `[::ffff:10.0.0.1]`, `[::10.0.0.1]`, `[64:ff9b::a00:1]`, `[2002:a00:1::]` and `[2001:0:a00:1::f5ff:fffe]`
- **THEN** it refuses each one

#### Scenario: The addresses beside a refused network
- **GIVEN** the rules of the released server
- **WHEN** the server checks URLs with the hosts `172.32.0.1`, `198.17.255.255` and `198.20.0.1`
- **THEN** it accepts each one

#### Scenario: A name with a local address
- **WHEN** a client asks for a picture whose host is `localhost`
- **THEN** the answer is a failure that says that the address is not public

#### Scenario: A redirect to a local address
- **GIVEN** a host that the server can reach answers with a redirect to `https://10.0.0.1/a.png`
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that says that the address is not public

#### Scenario: A proxy in the environment
- **GIVEN** the `mu` binary started with `HTTPS_PROXY` set to a local listener, and an event that names `https://localhost/a.png`
- **WHEN** a client calls `GetImage` for it
- **THEN** the listener gets no connection

### Requirement: A redirect follows the rules of the first URL
The server SHALL follow at most 3 redirects for one picture. IF the target of a redirect is not `https`, has a port other than 443, or holds a user name or a password, THEN the server SHALL NOT follow it.

#### Scenario: Three redirects
- **GIVEN** a URL that gives the picture after 3 redirects
- **WHEN** a client asks for the picture
- **THEN** the answer holds the picture

#### Scenario: Four redirects
- **GIVEN** a URL that gives the picture after 4 redirects
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that says that there are too many redirects

#### Scenario: A redirect to http
- **GIVEN** a URL that redirects to a `http` URL
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure, and the target gets no connection

#### Scenario: A redirect to another port
- **GIVEN** a URL that redirects to a `https` host on a port other than 443
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure, and the target gets no connection

#### Scenario: A redirect with a user name
- **GIVEN** a URL that redirects to a `https` URL with a user name
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure, and the target gets no request

### Requirement: A request tells the host little
A request for a picture SHALL be a `GET` with the header `User-Agent: mu`. It SHALL hold no cookie, no referrer, no name of the world and no version of `mu`.

#### Scenario: The headers of a request
- **GIVEN** a host that set a cookie in the answer to an earlier picture and then redirects
- **WHEN** the server fetches another picture from it
- **THEN** each request has `User-Agent: mu`, and none has the header `Cookie` or `Referer`

### Requirement: A fetch has a size limit and a time limit
IF the body of a picture has more than 8 MiB, THEN the server SHALL stop the read there and answer with a failure. IF a fetch needs more than 20 seconds, with each redirect, the read and the decode in that time, THEN the server SHALL stop it and answer with a failure.

#### Scenario: A length over the limit
- **GIVEN** a host that announces a body of 9 MiB
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that names the limit of 8 MiB

#### Scenario: A body with no length
- **GIVEN** a host that announces no length and sends bytes with no end
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that names the limit of 8 MiB, and the connection closes

#### Scenario: A slow host
- **GIVEN** a host that sends one byte each second
- **WHEN** a client asks for the picture
- **THEN** after 20 seconds the answer is a failure that names the time limit

#### Scenario: A wait for the decode
- **GIVEN** a decode that runs, and the complete file of a second picture
- **WHEN** 20 seconds pass from the start of the second fetch
- **THEN** the answer for the second picture is a failure that names the time limit

#### Scenario: Slow redirects
- **GIVEN** a URL with 3 redirects, where each of the 4 answers takes 6 seconds
- **WHEN** a client asks for the picture
- **THEN** after 20 seconds the answer is a failure that names the time limit

#### Scenario: A body at the limit
- **GIVEN** a host that serves a picture of exactly 8 MiB, and one that serves a file of 8 MiB and 1 byte
- **WHEN** a client asks for both
- **THEN** the first answer holds the picture, and the second one is a failure that names the limit of 8 MiB

### Requirement: The content decides the type
The server SHALL decide the type of a file from its first bytes, and not from its name or its headers. IF the file is no PNG, JPEG, GIF or WebP, or if it does not decode, THEN the answer SHALL be a failure.

#### Scenario: A false header
- **GIVEN** a URL that ends in `.jpg`, whose host sends a PNG with the type `text/html`
- **WHEN** a client asks for the picture
- **THEN** the answer holds the picture

#### Scenario: A page in place of a picture
- **GIVEN** a URL that ends in `.png`, whose host sends an HTML page with the type `image/png`
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that says that the file is no picture

#### Scenario: A status that is no success
- **GIVEN** a host that answers with the status 404 and the bytes of a PNG
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that names the status 404

#### Scenario: A cut file
- **GIVEN** a host that sends the first half of a PNG
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure, and the next call for another picture works

### Requirement: A picture has a size limit after the decode
IF the header of a file names a picture of more than 128 MiB after the decode, THEN the server SHALL NOT decode it, and the answer SHALL be a failure. The server SHALL decode at most one picture at a time.

#### Scenario: A small file with a huge picture
- **GIVEN** a PNG of a few KiB whose header names 30000 by 30000 pixels
- **WHEN** a client asks for the picture
- **THEN** the answer is a failure that names the limit, and the server did not decode the file

#### Scenario: Two decodes
- **GIVEN** the server decodes one picture
- **WHEN** the file of a second picture is complete
- **THEN** its decode starts only after the first one ends, also if the client of the first one went away

#### Scenario: A picture at the limit
- **GIVEN** a PNG and a GIF of 8192 by 4096 pixels, which take 128 MiB, and a PNG with transparency of 8192 by 4097 pixels
- **WHEN** a client asks for each of them
- **THEN** the first two answers hold the picture, and the third one is a failure that names the limit

### Requirement: The server gives a clean and small picture
The server SHALL write each picture again as a PNG and give no byte of the file itself. It SHALL make a larger picture smaller to fit 960 by 960 pixels with its proportions, and it SHALL NOT make one larger. It SHALL turn a picture as its orientation tag says. For an animation, it SHALL give the first frame.

#### Scenario: A large picture
- **GIVEN** a host that serves a picture of 4000 by 2000 pixels
- **WHEN** a client asks for it
- **THEN** the answer holds a PNG of 960 by 480 pixels

#### Scenario: A picture on its side
- **GIVEN** a JPEG of 400 by 200 pixels whose orientation tag says a quarter turn
- **WHEN** a client asks for it
- **THEN** the answer holds a PNG of 200 by 400 pixels

#### Scenario: An animation
- **GIVEN** a GIF with a red frame and then a blue frame
- **WHEN** a client asks for it
- **THEN** the answer holds a red PNG

#### Scenario: The worst case fits one answer
- **GIVEN** a picture of 960 by 960 pixels of random colors with transparency
- **WHEN** a client asks for it through the API
- **THEN** the client gets the picture

### Requirement: The server keeps a picture in memory and on the disk
The server SHALL keep each picture in a file on the disk, and the ones that it used last also in memory. While it keeps a picture, it SHALL NOT fetch its URL again. It SHALL NOT give a kept picture 30 days or more after its fetch, also over a restart, and it SHALL delete such a picture from the file when it opens the file or adds a picture. It SHALL keep a failure for at most 10 minutes, and only in memory.

#### Scenario: Two clients
- **GIVEN** two clients that hold the same event
- **WHEN** both ask for its picture at the same time
- **THEN** both get it, and the host gets one request

#### Scenario: A restart
- **GIVEN** the server fetched a picture
- **WHEN** the server restarts, and a client asks for the picture
- **THEN** the answer holds the same content id, and the host gets no second request

#### Scenario: A picture that the memory lost
- **GIVEN** the memory dropped a picture, and the file holds it
- **WHEN** a client asks for it
- **THEN** the answer holds the picture, and the host gets no second request

#### Scenario: A failure stays
- **GIVEN** a host that answered with the status 404
- **WHEN** a client asks for the same URL after 9 minutes and again after 11 minutes
- **THEN** the host gets no request for the first call and one request for the second

#### Scenario: A picture gets old
- **GIVEN** the server fetched a picture
- **WHEN** a client asks for it 1 minute before the end of the 30 days and again 1 minute after it
- **THEN** the host gets no request for the first call and one request for the second

#### Scenario: A picture gets old after a restart
- **GIVEN** the server fetched a picture, restarted after 29 days, and then gave the picture again
- **WHEN** a client asks for it 31 days after the fetch
- **THEN** the host gets a second request

#### Scenario: Nobody asks for an old picture
- **GIVEN** a file with a picture that is 31 days old
- **WHEN** another picture comes
- **THEN** the file no longer holds the old picture or its URL

### Requirement: The kept pictures have a fixed size
The kept pictures, URLs and failures SHALL take at most 32 MiB in memory. The file SHALL hold at most 512 MiB of pictures and at most 10000 URLs. WHEN a new picture goes past a limit, the server SHALL drop the pictures or URLs that nobody used for the longest time first.

#### Scenario: More pictures than the memory holds
- **WHEN** the server gets pictures with more than 32 MiB together
- **THEN** the memory holds at most 32 MiB with the newest picture and without the one that nobody used for the longest time, and the file holds each of the pictures

#### Scenario: More pictures than the file holds
- **GIVEN** a full file, whose oldest picture a client got again a moment ago from the memory
- **WHEN** one more picture comes
- **THEN** the file holds at most 512 MiB of pictures, and the dropped one is the picture that nobody used for the longest time

#### Scenario: One picture at many URLs
- **GIVEN** a file with 10000 URLs of one picture
- **WHEN** the same picture comes from one more URL
- **THEN** the file holds 10000 URLs, the picture one time, and no longer the URL that nobody used for the longest time

### Requirement: The file of the pictures is private and can go
Only the user of the server SHALL be able to read the file of the pictures. The server SHALL make the file with the first picture that it keeps. IF the file is damaged or has a format that the server does not know, THEN the server SHALL make a new one and log one warning. IF the server cannot use the file, THEN it SHALL still give each picture, and it SHALL log one warning with no URL.

#### Scenario: No pictures
- **GIVEN** a server whose worlds have `images.mode = "off"`
- **WHEN** the games send URLs of pictures
- **THEN** the server makes no file for the pictures

#### Scenario: The permissions
- **WHEN** the server keeps its first picture
- **THEN** the file has the permissions 0600

#### Scenario: A damaged file
- **GIVEN** a file of the pictures with bytes that are no database
- **WHEN** a client asks for a picture
- **THEN** the answer holds the picture, and after a restart the file gives it

#### Scenario: A damaged page in the file
- **GIVEN** a file of the pictures with a good header and damaged pages after it
- **WHEN** a client asks for a picture
- **THEN** the answer holds the picture, and after a restart the file gives it

#### Scenario: A damaged picture in the file
- **GIVEN** a file where the bytes of one picture do not match its content id
- **WHEN** a client asks for that picture
- **THEN** the server fetches it again, and the client gets no damaged byte

#### Scenario: A directory with no write permission
- **GIVEN** a directory of the cache that the server cannot write
- **WHEN** a client asks for two pictures
- **THEN** both answers hold the picture, and the log holds one warning that names the file and no URL

### Requirement: The fetches of a world have a rate limit
The server SHALL let each world start 30 fetches at once, and then one more for each 2 seconds. WHEN a call needs a fetch past that limit, the server SHALL answer with a failure that says that a later call can work. It SHALL NOT keep that failure.

#### Scenario: Many URLs
- **GIVEN** a world whose game sent 31 URLs of pictures
- **WHEN** a client asks for all of them in one second
- **THEN** the hosts get 30 requests, and the last answer says that a later call can work

#### Scenario: A few seconds after the limit
- **GIVEN** a world that reached its limit 3 seconds ago
- **WHEN** a client asks for two more pictures
- **THEN** the host of the first one gets a request, and the answer for the second one says that a later call can work

#### Scenario: After the limit
- **GIVEN** a world that reached its limit
- **WHEN** a client asks for the refused picture again after one minute
- **THEN** the answer holds the picture

#### Scenario: Another world
- **GIVEN** the world `alpha/aria` reached its limit
- **WHEN** a client asks for a picture of `beta/bryn`
- **THEN** the answer holds the picture

#### Scenario: A kept picture
- **GIVEN** a world that reached its limit
- **WHEN** a client asks for a picture that the server keeps
- **THEN** the answer holds the picture

### Requirement: The server runs few fetches at the same time
The server SHALL run at most 4 fetches at the same time for all worlds. IF a fetch cannot start in 5 seconds because of that limit, THEN the server SHALL answer with a failure that says that a later call can work. It SHALL NOT keep that failure.

#### Scenario: A fifth fetch waits
- **GIVEN** 4 fetches that run
- **WHEN** a client asks for a fifth picture, and one of the 4 ends after 1 second
- **THEN** the answer holds the fifth picture

#### Scenario: A fifth fetch waits too long
- **GIVEN** 4 fetches from hosts that do not answer
- **WHEN** a client asks for a fifth picture
- **THEN** after 5 seconds the answer says that a later call can work, and the host of the fifth picture got no connection

### Requirement: A failure says whether a later call can work
A failure of `GetImage` SHALL say whether a later call can work. It SHALL say so for a limit of the server, the time limit, a lost or refused connection, a name that does not resolve, and the status 429 or 500 to 599. For each other failure it SHALL say that a later call cannot work.

#### Scenario: A busy host
- **WHEN** the host answers with the status 503
- **THEN** the failure says that a later call can work

#### Scenario: A lost connection
- **WHEN** the host closes the connection in the middle of the body
- **THEN** the failure says that a later call can work

#### Scenario: An answer that is no HTTP
- **WHEN** the host sends an answer that breaks the rules of HTTP, for example with the length `abc`
- **THEN** the failure says that a later call cannot work

#### Scenario: A name that no certificate can hold
- **WHEN** the name of the host has a part of 64 letters
- **THEN** the failure says that a later call cannot work

#### Scenario: A name with only local addresses
- **WHEN** each address of the host is one that the server refuses
- **THEN** the failure says that a later call cannot work

#### Scenario: A missing picture
- **WHEN** the host answers with the status 404
- **THEN** the failure says that a later call cannot work
