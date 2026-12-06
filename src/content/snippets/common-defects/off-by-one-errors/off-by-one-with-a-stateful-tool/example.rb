# STATEFUL TOOL: a mutated offset added to the loop index
offset = 1
arr.each_with_index do |_, i|
  puts arr[i + offset]   # last read is arr[size] -> nil
end

# RIGHT: no offset; iterate the values directly
arr.each { |v| puts v }