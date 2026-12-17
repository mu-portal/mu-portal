# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the request.

The request asks for a proposed answer to each open point and says that the owner decides after the plan review. So each answer to Q1 to Q4 is a proposal of the author that the owner did not confirm yet. The owner answered Q5. If the owner decides in another way, the artifacts change before the work starts.

## Questions

### Q1: Does the change cover only a URL in plain text, or also Pueblo, MXP and GMCP?

**Answer:** Proposed by the author, not confirmed: only a URL in plain text. It is the case that the owner meets in real games. The three protocols each need a part that does not exist, and they can use the same fetch and the same image line later.

### Q2: Where does the fetch run, and when?

**Answer:** Proposed by the author, not confirmed: in the server, one time for all clients, when the first client asks for the picture. The event names only the URLs. The call gives the content id, the size in pixels and a PNG.

### Q3: How does mu know that a URL is a picture?

**Answer:** Proposed by the author, not confirmed: an `https` URL whose path ends in the extension of a picture is a candidate. The content of the file then decides. A URL with no such extension gets no fetch, because a fetch of any link can do something, such as use up a login link.

### Q4: What is the setting of a world, and what is its default?

**Answer:** Proposed by the author, not confirmed: `images.mode` with `"off"` and `"fetch"`, and the default `"off"`. A player can turn it on for all worlds in `global.toml`.

### Q5: Where does the cache live, and how long does a picture stay?

**Answer:** The owner said: "storage in memory _alone_ is what not to do. a fixed memory size, the rest goes to disk". So the server keeps a fixed size in memory, and the rest in a file. The owner also chose `moka` with SQLite over `foyer`. The numbers are proposals of the author and not confirmed: 32 MiB in memory, 512 MiB on the disk, and 30 days.
