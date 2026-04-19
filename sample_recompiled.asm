                                               ; 004E from 7A8D (DD1,208,???)
                                               ; 004E from 0053 (DD1,208,???)
label_004e:    MB      C, P4.1
               JGE     label_008b
               JRNZ    DP, label_004e
               MOVB    P2, #0ffh
               RB      TCON0.2
               SB      TCON0.2
               CLRB    A
               STB     A, ADSCAN
               STB     A, ADSEL
               MOV     IE, #040h
               MOVB    TCON1, #0e0h
               CLR     IRQ
               SB      P4SF.1
               MOV     TM1, #0ffffh
               SB      TCON1.4
               SB      SBYCON.2
               LB      A, #005h
               STB     A, STPACP
