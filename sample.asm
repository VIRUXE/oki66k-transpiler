                                               ; 004E from 7A8D (DD1,208,???)
                                               ; 004E from 0053 (DD1,208,???)
label_004e:     MB      C, P4.1                ; 004E 1 208 ??? C52C29
                JGE     label_008b             ; 0051 1 208 ??? CD38
                JRNZ    DP, label_004e         ; 0053 1 208 ??? 30F9
                MOVB    P2, #0ffh              ; 0055 1 208 ??? C52498FF
                RB      TCON0.2                ; 0059 1 208 ??? C5400A
                SB      TCON0.2                ; 005C 1 208 ??? C5401A
                CLRB    A                      ; 005F 0 208 ??? FA
                STB     A, ADSCAN              ; 0060 0 208 ??? D558
                STB     A, ADSEL               ; 0062 0 208 ??? D559
                MOV     IE, #00040h            ; 0064 0 208 ??? B51A984000
                MOVB    TCON1, #0e0h           ; 0069 0 208 ??? C54198E0
                CLR     IRQ                    ; 006D 0 208 ??? B51815
                SB      P4SF.1                 ; 0070 0 208 ??? C52E19
                MOV     TM1, #0ffffh           ; 0073 0 208 ??? B53498FFFF
                SB      TCON1.4                ; 0078 0 208 ??? C5411C
                SB      SBYCON.2               ; 007B 0 208 ??? C5101A
                LB      A, #005h               ; 007E 0 208 ??? 7705
                STB     A, STPACP              ; 0080 0 208 ??? D513
