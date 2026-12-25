/* What the files beside this one are made from: make.sh. */
__attribute__((noinline)) int reads_a_wrong_address(volatile int *place) {
  return *place;
}
int start(void) { return reads_a_wrong_address((volatile int *)8); }
