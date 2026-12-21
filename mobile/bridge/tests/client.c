#include "sitterlight.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    static const uint8_t message[] = "{\"op\":\"view\"}";
    assert(sl_version()==1);
    uint8_t bytes[4096];
    size_t size=fread(bytes,1,sizeof bytes,stdin);
    assert(size>0 && size<sizeof bytes);
    SlBuffer view=sl_request_v1(bytes,size,message,sizeof message-1);
    assert(!view.status && view.len>64 && view.len<16384);
    char json[16384]={0};
    memcpy(json,view.ptr,view.len);
    assert(strstr(json,"500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e"));
    sl_free_v1(view);
    SlBuffer invalid=sl_request_v1(NULL,4,message,sizeof message-1);
    assert(invalid.status!=0);
    sl_free_v1(invalid);
    SlBuffer large=sl_request_v1(bytes,SIZE_MAX,message,sizeof message-1);
    assert(large.status!=0);
    sl_free_v1(large);
    puts("Sitterlight C ABI and replay verified");
}
