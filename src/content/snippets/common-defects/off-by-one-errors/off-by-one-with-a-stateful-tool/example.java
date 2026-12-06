// STATEFUL TOOL: manual for-loop control mutates the index
int n = list.size();
for (int i = 0; i <= n; i++) {   // <= reads index size -> exception
    System.out.println(list.get(i));
}

// RIGHT: half-open bound, no manual index
list.forEach(System.out::println);