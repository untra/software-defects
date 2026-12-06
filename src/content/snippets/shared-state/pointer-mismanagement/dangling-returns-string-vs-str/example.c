/* SMELL: returning the address of a stack local */
char *greeting(void) {
    char buf[3] = "hi";
    return buf;          /* buf dies when the function returns */
}

/* RIGHT: heap-allocate (caller frees) or pass a buffer in */
char *greeting(void) { return strdup("hi"); }