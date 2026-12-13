-- Evennia: `page`, the names with commas, ` = ` and the text. A pose in a page is `:` before the
-- text, so the mark `;` becomes `:`. With no name, Evennia pages the last accounts paged.
local mux = require("@mu/mux")

-- A page with `;` and no name. `mux.page` needs a `=`, so it reads the line with a stand-in name.
local function pose_to_the_last(line)
	if string.find(line, "=", 1, true) then
		return nil
	end
	local page = mux.page((string.gsub(line, "%s+", " x=", 1)))
	if page and page.mark == ";" then
		return "page :" .. page.text
	end
	return nil
end

mu.on_input(function(line)
	local page = mux.page(line)
	if page == nil then
		return pose_to_the_last(line)
	end
	local mark = page.mark and ":" or ""
	return "page " .. mux.join(page.names, ",", false) .. " = " .. mark .. page.text
end)
