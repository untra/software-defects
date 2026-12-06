# WRONG: .. is inclusive, so it reads one past the end
(0..arr.length).each { |i| puts arr[i] }   # last is arr[length] -> nil

# RIGHT: ... is exclusive (or just iterate the values)
(0...arr.length).each { |i| puts arr[i] }
arr.each { |v| puts v }