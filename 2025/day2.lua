function mysplit(inputstr, sep)
	if sep == nil then
		sep = "%s"
	end
	local t = {}
	for str in string.gmatch(inputstr, "([^" .. sep .. "]+)") do
		table.insert(t, str)
	end
	return t
end

function atoi(s)
	k = 1
	rs = 0
	for i = #s, 1, -1 do
		rs = rs + k * s:sub(i, i) - "0"
		k = k * 10
	end
	if s:sub(1, 1) == "L" then
		rs = rs * -1
	end
	return rs
end

function isValid(n)
	local a = {}
	local pre = n
	while n > 0 do
		table.insert(a, n % 10)
		n = n // 10
	end
	local len = #a
	local valid = false
	for k = 1, len // 2 do
		if valid then
			return true
		end
		if len % k ~= 0 then
			goto continue
		end
		for j = 1, k do
			for i = k, len - k, k do
				if a[j] ~= a[j + i] then
					-- print("n=", pre)
					-- print("i=", i)
					-- print("j=", j)
					-- print("k=", k)
					goto continue
				end
			end
		end
		valid = true
		print("haha: ", pre)

		::continue::
	end
	return valid
end

function solution1(input)
	local a = mysplit(input, ",")
	local sum = 0

	for i = 1, #a do
		local pair = mysplit(a[i], "-")
		local a = atoi(pair[1])
		local b = atoi(pair[2])
		-- print("\n-----a: ", a)
		-- print("b: ", b)
		for j = a, b do
			if isValid(j) then
				sum = sum + j
			end
		end
	end
	return sum
end

input =
	"92916254-92945956,5454498003-5454580069,28-45,4615-7998,4747396917-4747534264,272993-389376,36290651-36423050,177-310,3246326-3418616,48-93,894714-949755,952007-1003147,3-16,632-1029,420-581,585519115-585673174,1041-1698,27443-39304,71589003-71823870,97-142,2790995-2837912,579556301-579617006,653443-674678,1515120817-1515176202,13504-20701,1896-3566,8359-13220,51924-98061,505196-638209,67070129-67263432,694648-751703,8892865662-8892912125"

example1 =
	"11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124"
tc1 = "1188511880-1188511890"
print(solution1(tc1))
print("--------")
print(solution1(input))
