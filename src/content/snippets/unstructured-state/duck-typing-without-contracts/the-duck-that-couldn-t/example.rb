# reduce is assumed, so a non-enumerable blows up mid-iteration
def total(collection)
  collection.reduce(0) { |sum, x| sum + x }   # NoMethodError if no #reduce
end

total(42)   # Integer has no #reduce -> crash far from the caller