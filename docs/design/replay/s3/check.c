#include <stdint.h>
#include <assert.h>
#include <stdio.h>
extern uint8_t decide(uint16_t, uint64_t, uint8_t);
extern void reset_keys(void);
int main(void) {
    for(int i=0;i<2;i++){
        uint16_t code=i?37:14;
        uint64_t flags=(1ULL<<19)|(i?0x40:0x20);
        assert(decide(code,flags,0)==2+i);
        assert(decide(code,flags,1)==1);
        assert(decide(i?61:58,0,3)==0);
        assert(decide(code,0,2)==1);
        assert(decide(code,flags|(1ULL<<17),0)==0);
        assert(decide(code,flags,2)==0);
        assert(decide(code,flags,0)==2+i);
        reset_keys();
        assert(decide(code,flags,2)==0);
    }
    puts("Both actions, repeat, early Option release, Shift pass-through and reset passed in the standalone bridge.");
}
