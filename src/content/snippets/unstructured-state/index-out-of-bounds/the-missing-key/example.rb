# Brittle parsing chained on positional assumptions
valid = href_attrs.length == 2 &&
        href_attrs[0] == 'href' &&
        href_attrs[1].start_with?('"')   # NoMethodError if [1] is nil

# RIGHT: guard each assumption, or parse with a real library
valid = href_attrs.length == 2 &&
        href_attrs[0] == 'href' &&
        href_attrs[1].to_s.start_with?('"')