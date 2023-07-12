C->S INIT_INIT

three challenge
char major
char minor
char patch
char = 'r' // protocol
char hdid_len
raw_string hdid(hdid_len)

S->C INIT_INIT

InitReply reply_code
union(reply_code)
{
Ok: ok
{
8 , 6, FB, 72, 52, 5D, AD, 5, 3A, E5, 8, 73
1A, 2, 39, 9F, 9A, 81, B , 7, EA, 8C, 5, CA
23, 3, 5A, F , 9D, BD, B , 7, 55, 13, 2, E
}
}
