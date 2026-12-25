target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [32 x i8] zeroinitializer
@"BENCHHI&" = internal global [1 x i32] zeroinitializer, align 4
@"BENCHLO&" = internal global [1 x i32] zeroinitializer, align 4
@"R%" = internal global [18 x i8] zeroinitializer
@"G%" = internal global [18 x i8] zeroinitializer
@"B%" = internal global [18 x i8] zeroinitializer
@"R1%" = internal global [18 x i8] zeroinitializer
@"G1%" = internal global [18 x i8] zeroinitializer
@"B1%" = internal global [18 x i8] zeroinitializer
@"FPOS%" = internal global [18 x i8] zeroinitializer
@"FONTS%" = internal global [18 x i8] zeroinitializer
@"FSIN4%" = internal unnamed_addr global [922 x i16] zeroinitializer, align 2
@"FSIN1%" = internal unnamed_addr global [1132 x i16] zeroinitializer, align 2
@"FSIN2%" = internal global [1598 x i16] zeroinitializer, align 2
@"FSIN2%$descriptor" = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"FSIN2%" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr getelementptr (i8, ptr @"FSIN2%", i16 1280), [6 x i8] c"\02\00>\06\80\FD" }>
@"FSIN3%" = internal global [1512 x i16] zeroinitializer, align 2
@"FSIN3%$descriptor" = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"FSIN3%" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr getelementptr (i8, ptr @"FSIN3%", i16 1280), [6 x i8] c"\02\00\E8\05\80\FD" }>
@"MOD256128%" = internal unnamed_addr global [337 x i16] zeroinitializer, align 2
@"SP%" = internal unnamed_addr global [16385 x i16] zeroinitializer, align 2
@"DT%" = internal unnamed_addr global [373 x i16] zeroinitializer, align 2
@"DT100%" = internal unnamed_addr global [361 x i16] zeroinitializer, align 2
@"CD%" = internal unnamed_addr global [1793 x i16] zeroinitializer, align 2
@"DSX%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"DSY%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"PSX%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"PSY%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"XP1%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"YP1%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"YY%" = internal unnamed_addr global [11 x i16] zeroinitializer, align 2
@"EPI6%" = internal unnamed_addr global [6 x i16] zeroinitializer, align 2
@"EPI36%" = internal unnamed_addr global [6 x i16] zeroinitializer, align 2
@"CY%" = internal unnamed_addr global [401 x i16] zeroinitializer, align 2
@"SLA%" = internal unnamed_addr global [321 x i16] zeroinitializer, align 2
@"SLB%" = internal unnamed_addr global [321 x i16] zeroinitializer, align 2
@"SC%" = internal unnamed_addr global [321 x i16] zeroinitializer, align 2
@"DIV2%" = internal unnamed_addr global [256 x i16] zeroinitializer, align 2
@"MUL32%" = internal unnamed_addr global [33 x i16] zeroinitializer, align 2
@"MUL128%" = internal unnamed_addr global [129 x i16] zeroinitializer, align 2
@"FS%" = internal unnamed_addr global [200 x i16] zeroinitializer, align 2
@"KON%" = internal unnamed_addr global [128 x i16] zeroinitializer, align 2
@"KA%" = internal unnamed_addr global [5 x i16] zeroinitializer, align 2
@TEXT$ = internal global [22 x i8] zeroinitializer
@"X!" = internal global [18 x i8] zeroinitializer
@"Y!" = internal global [18 x i8] zeroinitializer
@"Z!" = internal global [18 x i8] zeroinitializer
@"XO%" = internal global [18 x i8] zeroinitializer
@"YO%" = internal global [18 x i8] zeroinitializer
@"ZO%" = internal global [18 x i8] zeroinitializer
@"XS%" = internal global [22 x i8] zeroinitializer
@"YS%" = internal global [22 x i8] zeroinitializer
@"YPK&" = internal global [18 x i8] zeroinitializer
@"ZPO%" = internal global [18 x i8] zeroinitializer
@$arguments$85 = internal global [242 x i8] zeroinitializer
@$string35 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string35, i16 4), [8 x i8] c"-COPPER\00" }>
@"XIT%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@A$ = internal global [4 x i8] zeroinitializer
@$string36 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0B\00", ptr getelementptr (i8, ptr @$string36, i16 4), [12 x i8] c"fonts16.fnt\00" }>
@C$ = internal global [4 x i8] zeroinitializer
@$string37 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string37, i16 4), [2 x i8] c" \00" }>
@$string38 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string38, i16 4), [20 x i8] c"   Ok! Let's get    " }>
@$string39 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string39, i16 4), [20 x i8] c"  serious now :)    " }>
@$string40 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string40, i16 4), [20 x i8] c"                    " }>
@$string41 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string41, i16 4), [20 x i8] c" Hopefully you will " }>
@$string42 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string42, i16 4), [20 x i8] c"see a nice demo from" }>
@$string43 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string43, i16 4), [20 x i8] c"my side and not old " }>
@$string44 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string44, i16 4), [20 x i8] c"  prehistoric line  " }>
@$string45 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string45, i16 4), [20 x i8] c" drawing and lame   " }>
@$string46 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string46, i16 4), [20 x i8] c"oldstyle qbasic code" }>
@$string47 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string47, i16 4), [20 x i8] c"                    " }>
@$string48 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string48, i16 4), [20 x i8] c" But let's crosfade " }>
@$string49 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string49, i16 4), [20 x i8] c" some more text now!" }>
@$string50 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string50, i16 4), [20 x i8] c"  Optimus presents  " }>
@$string51 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string51, i16 4), [20 x i8] c"  a demo done in a  " }>
@$string52 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string52, i16 4), [20 x i8] c" hurry by connecting" }>
@$string53 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string53, i16 4), [20 x i8] c"  various older or  " }>
@$string54 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string54, i16 4), [20 x i8] c" newer sources into " }>
@$string55 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string55, i16 4), [20 x i8] c" the main programm. " }>
@$string56 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string56, i16 4), [20 x i8] c"                    " }>
@$string57 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string57, i16 4), [20 x i8] c" All coded in pure  " }>
@$string58 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string58, i16 4), [20 x i8] c"  Quickbasic 4.5    " }>
@$string59 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string59, i16 4), [20 x i8] c"  Use ffix.com for  " }>
@$string60 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string60, i16 4), [20 x i8] c"  maximum pleasure  " }>
@$string61 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string61, i16 4), [20 x i8] c"                    " }>
@$string62 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string62, i16 4), [20 x i8] c"  Featuring effects " }>
@$string63 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string63, i16 4), [20 x i8] c"like Sphere mapping " }>
@$string64 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string64, i16 4), [20 x i8] c"circle blobs,rgb8bpp" }>
@$string65 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string65, i16 4), [20 x i8] c"lights, zoom distort" }>
@$string66 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string66, i16 4), [20 x i8] c"plasma inside blob, " }>
@$string67 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string67, i16 4), [20 x i8] c"hardware raster fx  " }>
@$string68 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string68, i16 4), [20 x i8] c"3d dots and a simple" }>
@$string69 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string69, i16 4), [20 x i8] c"raycaster engine.   " }>
@$string70 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string70, i16 4), [20 x i8] c"    Some are not so " }>
@$string71 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string71, i16 4), [20 x i8] c"optimized as I could" }>
@$string72 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string72, i16 4), [20 x i8] c"and few have several" }>
@$string73 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string73, i16 4), [20 x i8] c"bugs too..          " }>
@$string74 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string74, i16 4), [20 x i8] c"They still run at   " }>
@$string75 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string75, i16 4), [20 x i8] c"full frame rate in  " }>
@$string76 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string76, i16 4), [20 x i8] c"my AMDK6-2/500Mhz,  " }>
@$string77 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string77, i16 4), [20 x i8] c"though I had thought" }>
@$string78 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string78, i16 4), [20 x i8] c"ways to optimize    " }>
@$string79 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string79, i16 4), [20 x i8] c"them even more.     " }>
@$string80 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string80, i16 4), [20 x i8] c"           Anyways.." }>
@$string81 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string81, i16 4), [20 x i8] c"lean back and enjoy!" }>
@$string82 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string82, i16 4), [20 x i8] c"                    " }>
@$string83 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string83, i16 4), [20 x i8] c" Optimus/Dirty Minds" }>
@$string84 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string84, i16 4), [20 x i8] c" Thessaloniki/Greece" }>
@$string85 = internal constant <{ [2 x i8], ptr, [20 x i8] }> <{ [2 x i8] c"\14\00", ptr getelementptr (i8, ptr @$string85, i16 4), [20 x i8] c" Saturday 25/05/2002" }>
@$string87 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0C\00", ptr getelementptr (i8, ptr @$string87, i16 4), [12 x i8] c"wolfmap0.wad" }>
@K$ = internal global [4 x i8] zeroinitializer
@$string88 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string88, i16 4), [2 x i8] c" \00" }>
@$string89 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\0A\00", ptr getelementptr (i8, ptr @$string89, i16 4), [10 x i8] c"3rdrec.rec" }>
@GI$ = internal global [4 x i8] zeroinitializer
@$string90 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string90, i16 4), [2 x i8] c" \00" }>
@GG$ = internal global [4 x i8] zeroinitializer
@$string91 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string91, i16 4), [2 x i8] c" \00" }>
@"GI%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"GG%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string92 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string92, i16 4) }>
@"PX%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"PY%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"PA%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"PS%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"RA!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"DPP%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"MAP%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"K%" = internal global [1 x i16] zeroinitializer, align 2
@"FPS%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"FILEI%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string94 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string94, i16 4) }>
@"NDTS%" = internal global [1 x i16] zeroinitializer, align 2
@"NDTSO%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"XC!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"YC!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"ZC!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"RXC!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"RYC!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"RZC!" = internal unnamed_addr global [1 x float] zeroinitializer, align 4
@"XP!" = internal global [1 x float] zeroinitializer, align 4
@"YP!" = internal global [1 x float] zeroinitializer, align 4
@"ZP!" = internal global [1 x float] zeroinitializer, align 4
@"OBJ%" = internal global [1 x i16] zeroinitializer, align 2
@"FTYPE%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"GGI%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@"NLNS%" = internal global [1 x i16] zeroinitializer, align 2
@"NPLS%" = internal global [1 x i16] zeroinitializer, align 2
@$string95 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string95, i16 4) }>
@$string97 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string97, i16 4), [2 x i8] c" \00" }>
@$string98 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string98, i16 4), [2 x i8] c" \00" }>
@b$seg = external global [2 x i8]
@$string100 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\09\00", ptr getelementptr (i8, ptr @$string100, i16 4), [10 x i8] c"3drec.001\00" }>
@$string101 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string101, i16 4), [2 x i8] c"x\00" }>
@$string102 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string102, i16 4) }>
@$string103 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string103, i16 4), [2 x i8] c"s\00" }>
@$string104 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string104, i16 4), [2 x i8] c"S\00" }>
@$string105 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string105, i16 4) }>
@$string106 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string106, i16 4), [2 x i8] c"d\00" }>
@$string107 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string107, i16 4), [2 x i8] c"D\00" }>
@$string108 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string108, i16 4) }>
@$string109 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string109, i16 4), [2 x i8] c"f\00" }>
@$string110 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string110, i16 4), [2 x i8] c"F\00" }>
@$string111 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string111, i16 4) }>
@$string112 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string112, i16 4), [2 x i8] c"g\00" }>
@$string113 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string113, i16 4), [2 x i8] c"G\00" }>
@$string114 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string114, i16 4) }>
@$string115 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string115, i16 4), [2 x i8] c"h\00" }>
@$string116 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string116, i16 4), [2 x i8] c"H\00" }>
@$string117 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0C\00", ptr getelementptr (i8, ptr @$string117, i16 4), [12 x i8] c"hiteapot.3do" }>
@$string118 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string118, i16 4) }>
@$string119 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string119, i16 4), [2 x i8] c"j\00" }>
@$string120 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string120, i16 4), [2 x i8] c"J\00" }>
@$string121 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string121, i16 4), [8 x i8] c"cow.3do\00" }>
@$string122 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string122, i16 4) }>
@$string123 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string123, i16 4), [2 x i8] c",\00" }>
@$string124 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string124, i16 4), [2 x i8] c"<\00" }>
@$string125 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string125, i16 4) }>
@$string126 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string126, i16 4), [2 x i8] c".\00" }>
@$string127 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string127, i16 4), [2 x i8] c">\00" }>
@$string128 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string128, i16 4) }>
@$string129 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string129, i16 4), [2 x i8] c"k\00" }>
@$string130 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string130, i16 4), [2 x i8] c"K\00" }>
@$string132 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string132, i16 4) }>
@$string133 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string133, i16 4), [2 x i8] c"l\00" }>
@$string134 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string134, i16 4), [2 x i8] c"L\00" }>
@$string135 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string135, i16 4) }>
@$string136 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string136, i16 4), [2 x i8] c"u\00" }>
@$string137 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string137, i16 4), [2 x i8] c"U\00" }>
@$string138 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string138, i16 4) }>
@$string139 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string139, i16 4), [2 x i8] c"y\00" }>
@$string140 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string140, i16 4), [2 x i8] c"Y\00" }>
@$string141 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string141, i16 4) }>
@$string142 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string142, i16 4), [2 x i8] c"m\00" }>
@$string143 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string143, i16 4), [2 x i8] c"M\00" }>
@$string144 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string144, i16 4) }>
@$string145 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string145, i16 4), [2 x i8] c"a\00" }>
@$string146 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string146, i16 4), [2 x i8] c"A\00" }>
@$string148 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string148, i16 4) }>
@$string149 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string149, i16 4), [2 x i8] c"Q\00" }>
@$string150 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string150, i16 4), [2 x i8] c"q\00" }>
@$string151 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string151, i16 4) }>
@$string152 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string152, i16 4), [2 x i8] c"o\00" }>
@$string153 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string153, i16 4), [2 x i8] c"O\00" }>
@$string154 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string154, i16 4) }>
@$string155 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string155, i16 4), [2 x i8] c"p\00" }>
@$string156 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string156, i16 4), [2 x i8] c"P\00" }>
@$string157 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string157, i16 4) }>
@$string158 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string158, i16 4), [2 x i8] c"-\00" }>
@$string160 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string160, i16 4) }>
@$string161 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string161, i16 4), [2 x i8] c"=\00" }>
@$string162 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string162, i16 4), [2 x i8] c"+\00" }>
@$string163 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string163, i16 4) }>
@$string164 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string164, i16 4), [2 x i8] c"z\00" }>
@$string165 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string165, i16 4), [2 x i8] c"Z\00" }>
@$string166 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string166, i16 4) }>
@$string167 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string167, i16 4), [2 x i8] c"x\00" }>
@$string168 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string168, i16 4), [2 x i8] c"X\00" }>
@$string169 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string169, i16 4), [2 x i8] c"4\00" }>
@$string171 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string171, i16 4) }>
@$string172 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string172, i16 4), [2 x i8] c"6\00" }>
@$string173 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string173, i16 4) }>
@$string174 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string174, i16 4), [2 x i8] c"8\00" }>
@$string175 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string175, i16 4) }>
@$string176 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string176, i16 4), [2 x i8] c"2\00" }>
@$string177 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string177, i16 4) }>
@$string178 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string178, i16 4), [2 x i8] c"7\00" }>
@$string179 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string179, i16 4) }>
@$string180 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string180, i16 4), [2 x i8] c"9\00" }>
@$string181 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string181, i16 4) }>
@$string182 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string182, i16 4), [2 x i8] c"w\00" }>
@$string183 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string183, i16 4), [2 x i8] c"W\00" }>
@$string184 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string184, i16 4) }>
@$string185 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string185, i16 4), [2 x i8] c"e\00" }>
@$string186 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string186, i16 4), [2 x i8] c"E\00" }>
@$string187 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string187, i16 4) }>
@$string188 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string188, i16 4), [2 x i8] c"r\00" }>
@$string189 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string189, i16 4), [2 x i8] c"R\00" }>
@$string190 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string190, i16 4) }>
@$string191 = internal constant <{ [2 x i8], ptr, [16 x i8] }> <{ [2 x i8] c"\10\00", ptr getelementptr (i8, ptr @$string191, i16 4), [16 x i8] c"Congratulations!" }>
@$string192 = internal constant <{ [2 x i8], ptr, [78 x i8] }> <{ [2 x i8] c"M\00", ptr getelementptr (i8, ptr @$string192, i16 4), [78 x i8] c"You have just found the secret part of the demo, even if I guess it was quite\00" }>
@$string193 = internal constant <{ [2 x i8], ptr, [78 x i8] }> <{ [2 x i8] c"M\00", ptr getelementptr (i8, ptr @$string193, i16 4), [78 x i8] c"easy, since I use to give away the source of every quickbasic demo of mine ;)\00" }>
@$string194 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"P\00", ptr getelementptr (i8, ptr @$string194, i16 4), [80 x i8] c"   These are supposed to be hardware fx inspired by Amiga, C64, CPC or any other" }>
@$string195 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"P\00", ptr getelementptr (i8, ptr @$string195, i16 4), [80 x i8] c"raster display computer that happens to exist. Quite unstable if you are running" }>
@$string196 = internal constant <{ [2 x i8], ptr, [74 x i8] }> <{ [2 x i8] c"I\00", ptr getelementptr (i8, ptr @$string196, i16 4), [74 x i8] c"them under windows, so I suggest to boot up in pure DOS and retry there..\00" }>
@$string197 = internal constant <{ [2 x i8], ptr, [78 x i8] }> <{ [2 x i8] c"N\00", ptr getelementptr (i8, ptr @$string197, i16 4), [78 x i8] c"   What you are just watching are called raster or copper bars. Originally 1st" }>
@$string198 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"O\00", ptr getelementptr (i8, ptr @$string198, i16 4), [80 x i8] c"seen in Amiga demos, giving to the machine the opportunity to display more than\00" }>
@$string199 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"P\00", ptr getelementptr (i8, ptr @$string199, i16 4), [80 x i8] c"the theoritical maximum number of colors (This is text mode!) in the screen (But" }>
@$string200 = internal constant <{ [2 x i8], ptr, [76 x i8] }> <{ [2 x i8] c"L\00", ptr getelementptr (i8, ptr @$string200, i16 4), [76 x i8] c"mostly used as horizontal colorfull lines and not per pixel. Do you remember" }>
@$string201 = internal constant <{ [2 x i8], ptr, [78 x i8] }> <{ [2 x i8] c"N\00", ptr getelementptr (i8, ptr @$string201, i16 4), [78 x i8] c"Shadow of the Beast or Agony, which used to have extra colors upon a colorfull" }>
@$string202 = internal constant <{ [2 x i8], ptr, [24 x i8] }> <{ [2 x i8] c"\17\00", ptr getelementptr (i8, ptr @$string202, i16 4), [24 x i8] c"sky in the background?)\00" }>
@$string203 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"P\00", ptr getelementptr (i8, ptr @$string203, i16 4), [80 x i8] c"   They are so simple fx, just changing the RGB values of just one color several" }>
@$string204 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"O\00", ptr getelementptr (i8, ptr @$string204, i16 4), [80 x i8] c"times in a frame, synced with the raster beam of the CRT (You can use the &HDA \00" }>
@$string205 = internal constant <{ [2 x i8], ptr, [80 x i8] }> <{ [2 x i8] c"O\00", ptr getelementptr (i8, ptr @$string205, i16 4), [80 x i8] c"port address you know from Vsync to use for horizontal syncing too, by checking\00" }>
@$string206 = internal constant <{ [2 x i8], ptr, [74 x i8] }> <{ [2 x i8] c"I\00", ptr getelementptr (i8, ptr @$string206, i16 4), [74 x i8] c" the 1st bit, in the similar way you did that for the 4th bit for Vsync!)\00" }>
@$string207 = internal constant <{ [2 x i8], ptr, [78 x i8] }> <{ [2 x i8] c"N\00", ptr getelementptr (i8, ptr @$string207, i16 4), [78 x i8] c"It seems that I have 2 go, unfortunatelly haven't explained you about the next" }>
@$string208 = internal constant <{ [2 x i8], ptr, [48 x i8] }> <{ [2 x i8] c"0\00", ptr getelementptr (i8, ptr @$string208, i16 4), [48 x i8] c"effects you are gonna see if you press any key.." }>
@$string209 = internal constant <{ [2 x i8], ptr, [60 x i8] }> <{ [2 x i8] c"<\00", ptr getelementptr (i8, ptr @$string209, i16 4), [60 x i8] c"                                                     Optimus" }>
@$string210 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string210, i16 4) }>
@$string211 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string211, i16 4) }>
@$string213 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string213, i16 4) }>
@$string214 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string214, i16 4) }>
@$string221 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string221, i16 4), [4 x i8] c"SAX!" }>
@$string222 = internal constant <{ [2 x i8], ptr, [22 x i8] }> <{ [2 x i8] c"\16\00", ptr getelementptr (i8, ptr @$string222, i16 4), [22 x i8] c"Not so serious side :)" }>
@$string223 = internal constant <{ [2 x i8], ptr, [40 x i8] }> <{ [2 x i8] c"(\00", ptr getelementptr (i8, ptr @$string223, i16 4), [40 x i8] c"Just for fun or boredom to draw anything" }>
@$string226 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string226, i16 4), [2 x i8] c" \00" }>
@$string227 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0B\00", ptr getelementptr (i8, ptr @$string227, i16 4), [12 x i8] c"qbrules.spr\00" }>
@$string228 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string228, i16 4), [2 x i8] c" \00" }>
@$string232 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\09\00", ptr getelementptr (i8, ptr @$string232, i16 4), [10 x i8] c"Press the\00" }>
@$string233 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string233, i16 4), [8 x i8] c"any key\00" }>
@$string234 = internal constant <{ [2 x i8], ptr, [26 x i8] }> <{ [2 x i8] c"\19\00", ptr getelementptr (i8, ptr @$string234, i16 4), [26 x i8] c" button to continue.. ;-)\00" }>
@$string235 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string235, i16 4) }>
@$string239 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0C\00", ptr getelementptr (i8, ptr @$string239, i16 4), [12 x i8] c"sphrprec.dat" }>
@$string240 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string240, i16 4) }>
@$string243 = internal constant <{ [2 x i8], ptr, [14 x i8] }> <{ [2 x i8] c"\0E\00", ptr getelementptr (i8, ptr @$string243, i16 4), [14 x i8] c"Still Sucking?" }>
@$string245 = internal constant <{ [2 x i8], ptr }> <{ [2 x i8] zeroinitializer, ptr getelementptr (i8, ptr @$string245, i16 4) }>
@$string246 = internal constant <{ [2 x i8], ptr, [12 x i8] }> <{ [2 x i8] c"\0C\00", ptr getelementptr (i8, ptr @$string246, i16 4), [12 x i8] c"qbinside.spr" }>
@$string247 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string247, i16 4), [2 x i8] c" \00" }>
@$string248 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string248, i16 4), [2 x i8] c"V\00" }>
@$string249 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string249, i16 4), [4 x i8] c".BIN" }>
@$string250 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string250, i16 4), [2 x i8] c"P\00" }>
@$string251 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string251, i16 4), [4 x i8] c".BIN" }>
@$string252 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string252, i16 4), [2 x i8] c"T\00" }>
@$string253 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string253, i16 4), [4 x i8] c".BIN" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn llrm-end-biased {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.$QB$ZBSS()
  store i16 1, ptr @$arguments$85, align 16, !tbaa !2
  store double 1.000000e+00, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 2), !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$RNZP(double 1.000000e+00)
  %0 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$FCMD()
  %1 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %0, ptr @$string35)
  %2 = icmp eq i16 %1, 0
  br i1 %2, label %b4, label %b6, !prof !83

b2:
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 0, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 320, i16 200)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 255, i16 -1, i16 2)
  store i16 1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 172), align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 172))
  tail call cc 1000 addrspace(1) void @SPHEREMAPLASMA()
  store i16 2, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 174), !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 174))
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @ZOOMDISTORT()
  store i16 3, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 176), align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 176))
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i16 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 178), !tbaa !2
  store i32 2031871, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 180), align 4
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 184), align 8
  store i16 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 188), align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 178), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 180), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 182), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 184), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 186), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 188))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  tail call cc 1000 addrspace(1) void @RGBLIGHTS()
  store i16 4, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 190), !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 190))
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 4, i16 257, ptr @"X!")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 4, i16 257, ptr @"Y!")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 4, i16 257, ptr @"Z!")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 2, i16 257, ptr @"XO%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 2, i16 257, ptr @"YO%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 2, i16 257, ptr @"ZO%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 0, i16 1, i16 2, i16 258, ptr @"XS%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4096, i16 0, i16 1, i16 2, i16 258, ptr @"YS%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 -100, i16 99, i16 4, i16 257, ptr @"YPK&")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 8, i16 2, i16 257, ptr @"ZPO%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  store i32 66362, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 16), align 16
  store i16 50, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 194), !tbaa !2
  br label %b63

b3:
  store i16 8, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 228), align 4, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 228))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b4:
  tail call cc 1000 addrspace(1) void @COPPER()
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b6:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  store i16 15, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 10), !tbaa !2
  tail call cc 1000 addrspace(1) void @DEEDLINESAX(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 10))
  store i32 140, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 12), align 4
  tail call cc 1000 addrspace(1) void @DEEDLINESAX(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 14))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  store i16 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 16), align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 16))
  tail call cc 1000 addrspace(1) void @SUCKING()
  store i16 140, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 18), !tbaa !2
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"R%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"G%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"B%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"R1%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"G1%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"B1%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 255, i16 2, i16 257, ptr @"FPOS%")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 22016, i16 2, i16 257, ptr @"FONTS%")
  tail call cc 1000 addrspace(1) void @SETCROSFADEPAL(ptr @"R%", ptr @"R1%", ptr @"G%", ptr @"G1%", ptr @"B%", ptr @"B1%")
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 20), align 4
  store i32 1, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 24), align 8
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 28), align 4
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 20), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 22), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 24), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 26), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 28), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 30))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string36, ptr @A$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string37, ptr @C$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr @A$, i16 1, i16 -1, i16 32)
  store i32 65791, ptr @$data, align 16
  br label %b8

b8:
  %3 = phi i16 [ %17, %b11 ], [ 0, %b6 ]
  %4 = phi i16 [ %16, %b11 ], [ 1, %b6 ]
  %5 = icmp sgt i16 %4, -1
  br i1 %5, label %b9, label %b10

b9:
  %6 = load i16, ptr @$data, align 16, !tbaa !2
  %7 = icmp sgt i16 %3, %6
  br i1 %7, label %b12, label %b11

b10:
  %8 = load i16, ptr @$data, align 16, !tbaa !2
  %9 = icmp slt i16 %3, %8
  br i1 %9, label %b12, label %b11

b11:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) addrspacecast (ptr @C$ to ptr addrspace(1)), i16 0)
  %10 = shl i16 %3, 1
  %11 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FPOS%", i16 2), !tbaa !2
  %12 = inttoptr i16 %11 to ptr addrspace(2), !llrm.descriptor !85
  %13 = addrspacecast ptr addrspace(2) %12 to ptr addrspace(1)
  %14 = getelementptr i8, ptr addrspace(1) %13, i16 %10
  %data3 = load ptr, ptr getelementptr (i8, ptr @C$, i16 2)
  %byte3 = load i8, ptr %data3
  %15 = zext i8 %byte3 to i16
  store i16 %15, ptr addrspace(1) %14, !tbaa !10
  %16 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 2), !tbaa !2
  %17 = add nsw i16 %16, %3
  br label %b8

b12:
  store i32 65621, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 4), align 4
  br label %b13

b13:
  %18 = phi i16 [ %133, %b22 ], [ 0, %b12 ]
  %19 = phi i16 [ %132, %b22 ], [ 1, %b12 ]
  %20 = icmp sgt i16 %19, -1
  br i1 %20, label %b14, label %b15

b14:
  %21 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 4), align 4, !tbaa !2
  %22 = icmp sgt i16 %18, %21
  br i1 %22, label %b17, label %b16

b15:
  %23 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 4), align 4, !tbaa !2
  %24 = icmp slt i16 %18, %23
  br i1 %24, label %b17, label %b16

b16:
  store i32 65551, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 8), align 8
  %25 = shl i16 %18, 8
  br label %b18

b17:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 1, i16 1)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 3, i16 0, i16 11, i16 4, i16 -32766, ptr @TEXT$)
  %26 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string38, ptr %26)
  %27 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %28 = getelementptr i8, ptr %27, i16 16
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string39, ptr %28)
  %29 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %30 = getelementptr i8, ptr %29, i16 32
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string40, ptr %30)
  %31 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %32 = getelementptr i8, ptr %31, i16 48
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string41, ptr %32)
  %33 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %34 = getelementptr i8, ptr %33, i16 64
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string42, ptr %34)
  %35 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %36 = getelementptr i8, ptr %35, i16 80
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string43, ptr %36)
  %37 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %38 = getelementptr i8, ptr %37, i16 96
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string44, ptr %38)
  %39 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %40 = getelementptr i8, ptr %39, i16 112
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string45, ptr %40)
  %41 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %42 = getelementptr i8, ptr %41, i16 128
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string46, ptr %42)
  %43 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %44 = getelementptr i8, ptr %43, i16 144
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string47, ptr %44)
  %45 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %46 = getelementptr i8, ptr %45, i16 160
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string48, ptr %46)
  %47 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %48 = getelementptr i8, ptr %47, i16 176
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string49, ptr %48)
  %49 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %50 = getelementptr i8, ptr %49, i16 4
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string50, ptr %50)
  %51 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %52 = getelementptr i8, ptr %51, i16 20
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string51, ptr %52)
  %53 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %54 = getelementptr i8, ptr %53, i16 36
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string52, ptr %54)
  %55 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %56 = getelementptr i8, ptr %55, i16 52
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string53, ptr %56)
  %57 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %58 = getelementptr i8, ptr %57, i16 68
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string54, ptr %58)
  %59 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %60 = getelementptr i8, ptr %59, i16 84
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string55, ptr %60)
  %61 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %62 = getelementptr i8, ptr %61, i16 100
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string56, ptr %62)
  %63 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %64 = getelementptr i8, ptr %63, i16 116
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string57, ptr %64)
  %65 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %66 = getelementptr i8, ptr %65, i16 132
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string58, ptr %66)
  %67 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %68 = getelementptr i8, ptr %67, i16 148
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string59, ptr %68)
  %69 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %70 = getelementptr i8, ptr %69, i16 164
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string60, ptr %70)
  %71 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %72 = getelementptr i8, ptr %71, i16 180
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string61, ptr %72)
  %73 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %74 = getelementptr i8, ptr %73, i16 8
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string62, ptr %74)
  %75 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %76 = getelementptr i8, ptr %75, i16 24
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string63, ptr %76)
  %77 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %78 = getelementptr i8, ptr %77, i16 40
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string64, ptr %78)
  %79 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %80 = getelementptr i8, ptr %79, i16 56
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string65, ptr %80)
  %81 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %82 = getelementptr i8, ptr %81, i16 72
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string66, ptr %82)
  %83 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %84 = getelementptr i8, ptr %83, i16 88
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string67, ptr %84)
  %85 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %86 = getelementptr i8, ptr %85, i16 104
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string68, ptr %86)
  %87 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %88 = getelementptr i8, ptr %87, i16 120
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string69, ptr %88)
  %89 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %90 = getelementptr i8, ptr %89, i16 136
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string70, ptr %90)
  %91 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %92 = getelementptr i8, ptr %91, i16 152
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string71, ptr %92)
  %93 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %94 = getelementptr i8, ptr %93, i16 168
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string72, ptr %94)
  %95 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %96 = getelementptr i8, ptr %95, i16 184
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string73, ptr %96)
  %97 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %98 = getelementptr i8, ptr %97, i16 12
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string74, ptr %98)
  %99 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %100 = getelementptr i8, ptr %99, i16 28
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string75, ptr %100)
  %101 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %102 = getelementptr i8, ptr %101, i16 44
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string76, ptr %102)
  %103 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %104 = getelementptr i8, ptr %103, i16 60
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string77, ptr %104)
  %105 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %106 = getelementptr i8, ptr %105, i16 76
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string78, ptr %106)
  %107 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %108 = getelementptr i8, ptr %107, i16 92
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string79, ptr %108)
  %109 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %110 = getelementptr i8, ptr %109, i16 108
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string80, ptr %110)
  %111 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %112 = getelementptr i8, ptr %111, i16 124
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string81, ptr %112)
  %113 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %114 = getelementptr i8, ptr %113, i16 140
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string82, ptr %114)
  %115 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %116 = getelementptr i8, ptr %115, i16 156
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string83, ptr %116)
  %117 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %118 = getelementptr i8, ptr %117, i16 172
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string84, ptr %118)
  %119 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %120 = getelementptr i8, ptr %119, i16 188
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string85, ptr %120)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  store i32 65536, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 32), align 16
  tail call cc 1000 addrspace(1) void @INITCROSFADEPICS(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 32), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 34))
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 36), align 4
  store i32 256, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 40), align 8
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 44), align 4
  tail call cc 1000 addrspace(1) void @FADEFROMCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 36), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 38), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 40), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 42), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 44), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 46))
  %121 = load i16, ptr @"XIT%", !tbaa !2
  %122 = icmp eq i16 %121, 1
  br i1 %122, label %b28, label %b30

b18:
  %123 = phi i16 [ %153, %b27 ], [ 0, %b16 ]
  %124 = phi i16 [ %152, %b27 ], [ 1, %b16 ]
  %125 = icmp sgt i16 %124, -1
  br i1 %125, label %b19, label %b20

b19:
  %126 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 8), align 8, !tbaa !2
  %127 = icmp sgt i16 %123, %126
  br i1 %127, label %b22, label %b21

b20:
  %128 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 8), align 8, !tbaa !2
  %129 = icmp slt i16 %123, %128
  br i1 %129, label %b22, label %b21

b21:
  store i32 65551, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 12), align 4
  %130 = shl i16 %123, 4
  %131 = add i16 %130, %25
  br label %b23

b22:
  %132 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 6), !tbaa !2
  %133 = add nsw i16 %132, %18
  br label %b13

b23:
  %134 = phi i16 [ %151, %b26 ], [ 0, %b21 ]
  %135 = phi i16 [ %150, %b26 ], [ 1, %b21 ]
  %136 = icmp sgt i16 %135, -1
  br i1 %136, label %b24, label %b25

b24:
  %137 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 12), align 4, !tbaa !2
  %138 = icmp sgt i16 %134, %137
  br i1 %138, label %b27, label %b26

b25:
  %139 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 12), align 4, !tbaa !2
  %140 = icmp slt i16 %134, %139
  br i1 %140, label %b27, label %b26

b26:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) addrspacecast (ptr @C$ to ptr addrspace(1)), i16 0)
  %141 = add i16 %131, %134
  %142 = shl i16 %141, 1
  %143 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FONTS%", i16 2), !tbaa !2
  %144 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FONTS%", i16 10), !tbaa !2
  %145 = inttoptr i16 %143 to ptr addrspace(2), !llrm.descriptor !85
  %146 = addrspacecast ptr addrspace(2) %145 to ptr addrspace(1)
  %147 = getelementptr i8, ptr addrspace(1) %146, i16 %144
  %148 = getelementptr i8, ptr addrspace(1) %147, i16 %142
  %data2 = load ptr, ptr getelementptr (i8, ptr @C$, i16 2)
  %byte2 = load i8, ptr %data2
  %149 = zext i8 %byte2 to i16
  store i16 %149, ptr addrspace(1) %148, !tbaa !14
  %150 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 14), !tbaa !2
  %151 = add nsw i16 %150, %134
  br label %b23

b27:
  %152 = load i16, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 10), !tbaa !2
  %153 = add nsw i16 %152, %123
  br label %b18

b28:
  store i16 2, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 48), align 16
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 52), align 4
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 56), align 8
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 48), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 50), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 52), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 54), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 56), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 58))
  br label %b2

b30:
  tail call cc 1000 addrspace(1) void @CROSFADE(ptr @"R%", ptr @"R1%", ptr @"G%", ptr @"G1%", ptr @"B%", ptr @"B1%")
  %154 = load i16, ptr @"XIT%", !tbaa !2
  %155 = icmp eq i16 %154, 1
  br i1 %155, label %b32, label %b34

b32:
  store i16 2, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 60), align 4
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 64), align 16
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 68), align 4
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 60), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 62), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 64), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 66), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 68), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 70))
  br label %b2

b34:
  store i32 65537, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 72), align 8
  tail call cc 1000 addrspace(1) void @INITCROSFADEPICS(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 72), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 74))
  tail call cc 1000 addrspace(1) void @SETCROSFADEPAL(ptr @"R%", ptr @"R1%", ptr @"G%", ptr @"G1%", ptr @"B%", ptr @"B1%")
  store i32 131073, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 76), align 4
  tail call cc 1000 addrspace(1) void @INITCROSFADEPICS(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 76), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 78))
  %156 = load i16, ptr @"XIT%", !tbaa !2
  %157 = icmp eq i16 %156, 1
  br i1 %157, label %b36, label %b38

b36:
  store i16 2, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 80), align 16
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 84), align 4
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 88), align 8
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 80), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 82), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 84), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 86), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 88), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 90))
  br label %b2

b38:
  tail call cc 1000 addrspace(1) void @CROSFADE(ptr @"R%", ptr @"R1%", ptr @"G%", ptr @"G1%", ptr @"B%", ptr @"B1%")
  %158 = load i16, ptr @"XIT%", !tbaa !2
  %159 = icmp eq i16 %158, 1
  br i1 %159, label %b40, label %b46

b40:
  store i16 2, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 92), align 4
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 96), align 16
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 100), align 4
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 92), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 94), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 96), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 98), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 100), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 102))
  br label %b2

b46:
  store i32 131074, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 116), align 4
  tail call cc 1000 addrspace(1) void @INITCROSFADEPICS(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 116), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 118))
  tail call cc 1000 addrspace(1) void @SETCROSFADEPAL(ptr @"R%", ptr @"R1%", ptr @"G%", ptr @"G1%", ptr @"B%", ptr @"B1%")
  store i32 196610, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 120), align 8
  tail call cc 1000 addrspace(1) void @INITCROSFADEPICS(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 120), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 122))
  tail call cc 1000 addrspace(1) void @CROSFADE(ptr @"R%", ptr @"R1%", ptr @"G%", ptr @"G1%", ptr @"B%", ptr @"B1%")
  %160 = load i16, ptr @"XIT%", !tbaa !2
  %161 = icmp eq i16 %160, 1
  br i1 %161, label %b48, label %b54

b48:
  store i16 2, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 124), align 4
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 128), align 16
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 132), align 4
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 124), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 126), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 128), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 130), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 132), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 134))
  br label %b2

b54:
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 148), align 4
  store i32 4129024, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 152), align 8
  store i32 4128831, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 156), align 4
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 148), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 150), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 152), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 154), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 156), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 158))
  %162 = load i16, ptr @"XIT%", !tbaa !2
  %163 = icmp eq i16 %162, 1
  br i1 %163, label %b56, label %b2

b56:
  store i16 2, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @GETPAL()
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 160), align 16
  store i32 64, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 164), align 4
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 168), align 8
  tail call cc 1000 addrspace(1) void @FADETOCOLOR(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 160), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 162), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 164), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 166), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 168), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 170))
  br label %b2

b63:
  %164 = phi i16 [ -1654, %b2 ], [ %179, %b66 ]
  %165 = phi i16 [ 0, %b2 ], [ %178, %b66 ]
  %166 = uitofp nneg i16 %165 to float
  %167 = fdiv float %166, 5.000000e+01
  %168 = tail call float @llvm.fabs.f32(float %167)
  %169 = fcmp ogt float %168, 0x41E0000000000000
  br i1 %169, label %b65, label %b66, !prof !83

b64:
  store i16 826, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 192), align 16, !tbaa !2
  store i32 99, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 20), align 4, !tbaa !2
  store i32 1, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 24), align 8, !tbaa !2
  %170 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YPK&", i16 2), !tbaa !2
  %171 = inttoptr i16 %170 to ptr addrspace(2), !llrm.descriptor !85
  %172 = addrspacecast ptr addrspace(2) %171 to ptr addrspace(1)
  br label %b70

b65:
  store i16 %165, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 192), align 16, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b66:
  %173 = tail call float @llvm.sin.f32(float %167)
  store i16 48, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 196), align 4, !tbaa !2
  %174 = fmul float %173, 4.800000e+01
  %175 = tail call i16 @llvm.lrint.i16.f32(float %174)
  %176 = getelementptr i8, ptr @"FSIN1%", i16 %164
  %177 = getelementptr i8, ptr %176, i16 1750
  store i16 %175, ptr %177, !tbaa !4
  %178 = add nuw nsw i16 %165, 1
  %179 = add nsw i16 %164, 2
  %exitcond = icmp eq i16 %179, 0
  br i1 %exitcond, label %b64, label %b63

b70:
  %180 = phi ptr addrspace(1) [ %172, %b64 ], [ %183, %b70 ]
  %181 = phi i32 [ 0, %b64 ], [ %182, %b70 ]
  store i32 %181, ptr addrspace(1) %180, !tbaa !16
  %182 = add nuw nsw i32 %181, 320
  %183 = getelementptr i8, ptr addrspace(1) %180, i16 4
  %exitcond1 = icmp eq i32 %182, 64000
  br i1 %exitcond1, label %b71, label %b70

b71:
  tail call cc 1000 addrspace(1) void @ACTIONS3D()
  store i16 5, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 198), !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 198))
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr @"FSIN2%$descriptor")
  tail call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr @"FSIN3%$descriptor")
  tail call cc 1000 addrspace(1) void @CYCLEBLOBS()
  store i16 6, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 200), align 8, !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 200))
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  tail call cc 1000 addrspace(1) void @PLASMABLOBS()
  store i16 7, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 202), !tbaa !2
  tail call cc 1000 addrspace(1) void @BENCHMARK(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 202))
  store i16 0, ptr @"XIT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 0, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 320, i16 200)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 255, i16 -1, i16 2)
  store i32 16711680, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 204), align 4
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 208), align 16
  store i32 4128768, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 212), align 4
  store i32 4128831, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 216), align 8
  tail call cc 1000 addrspace(1) void @SETPAL(ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 204), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 206), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 208), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 210), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 212), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 214), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 216), ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 218))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string87, ptr getelementptr inbounds nuw (i8, ptr @$data, i16 28))
  tail call cc 1000 addrspace(1) void @GETMAP(ptr getelementptr inbounds nuw (i8, ptr @$data, i16 28))
  tail call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr getelementptr inbounds nuw (i8, ptr @$data, i16 28))
  tail call cc 1000 addrspace(1) void @PRECALCULATIONS()
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string88, ptr @K$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string89, ptr @A$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string90, ptr @GI$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string91, ptr @GG$)
  store i16 0, ptr @"GI%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr @A$, i16 2, i16 -1, i16 32)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 2, ptr addrspace(1) addrspacecast (ptr @GI$ to ptr addrspace(1)), i16 0)
  %data1 = load ptr, ptr getelementptr (i8, ptr @GI$, i16 2)
  %byte1 = load i8, ptr %data1
  %184 = zext i8 %byte1 to i16
  store i16 %184, ptr @"GI%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 2, ptr addrspace(1) addrspacecast (ptr @GG$ to ptr addrspace(1)), i16 0)
  %data = load ptr, ptr getelementptr (i8, ptr @GG$, i16 2)
  %byte = load i8, ptr %data
  %185 = zext i8 %byte to i16
  store i16 %185, ptr @"GG%", !tbaa !2
  br label %b72

b72:
  %186 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %187 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %186, ptr @$string92)
  %188 = icmp ne i16 %187, 0
  br i1 %188, label %b72, label %b74

b74:
  store i16 96, ptr @"PX%", !tbaa !2
  store i16 96, ptr @"PY%", !tbaa !2
  store i16 90, ptr @"PA%", !tbaa !2
  store i16 3, ptr @"PS%", !tbaa !2
  store i32 20971580, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 220), align 4
  store float 1.875000e-01, ptr @"RA!", align 4, !tbaa !2
  store i16 30, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 224), align 16, !tbaa !2
  %189 = fdiv float 3.000000e+01, 0x404CA66660000000
  %190 = tail call float @llvm.fabs.f32(float %189)
  %191 = fcmp ogt float %190, 0x41E0000000000000
  br i1 %191, label %b75, label %b76, !prof !83

b75:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b76:
  %192 = tail call float @llvm.sin.f32(float %189)
  %193 = tail call float @llvm.cos.f32(float %189)
  %194 = fdiv float %192, %193
  store i16 160, ptr getelementptr inbounds nuw (i8, ptr @$arguments$85, i16 226), !tbaa !2
  %195 = fdiv float 1.600000e+02, %194
  %196 = tail call i16 @llvm.lrint.i16.f32(float %195)
  store i16 %196, ptr @"DPP%", !tbaa !2
  store i16 0, ptr @"MAP%", !tbaa !2
  store i16 0, ptr @"K%", !tbaa !2
  store i16 0, ptr @"FPS%", !tbaa !2
  store i16 0, ptr @"FILEI%", !tbaa !2
  br label %b77

b77:
  %197 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %198 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %197, ptr @$string94)
  %199 = icmp eq i16 %198, 0
  br i1 %199, label %b78, label %b3

b78:
  %200 = load i16, ptr @"FPS%", !tbaa !2
  %201 = add i16 %200, 1
  store i16 %201, ptr @"FPS%", !tbaa !2
  switch i16 %201, label %b91 [
    i16 558, label %202
    i16 2148, label %b83
    i16 3500, label %202
    i16 4760, label %b83
  ]

b83:
  br label %202

202:
  %sink = phi i16 [ 0, %b83 ], [ 1, %b78 ], [ 1, %b78 ]
  store i16 %sink, ptr @"MAP%", !tbaa !2
  br label %b91

b91:
  %203 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %204 = icmp eq i8 %203, 1
  br i1 %204, label %205, label %206

205:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %206

206:
  tail call cc 1000 addrspace(1) void @LOADRECORD()
  tail call cc 1000 addrspace(1) void @ACTIONS()
  %207 = load i16, ptr @"PY%", !tbaa !2
  %208 = sdiv i16 %207, 16
  %209 = getelementptr inbounds [2 x i8], ptr @"MUL128%", i16 %208
  %210 = load i16, ptr %209, !tbaa !4
  %211 = load i16, ptr @"PX%", !tbaa !2
  %212 = sdiv i16 %211, 16
  %213 = getelementptr [2 x i8], ptr @"SP%", i16 %210
  %214 = getelementptr [2 x i8], ptr %213, i16 %212
  store i16 64, ptr %214, !tbaa !4
  tail call cc 1000 addrspace(1) void @INTERSECTIONS()
  tail call cc 1000 addrspace(1) void @OUTPUT0()
  %215 = load i16, ptr @"FILEI%", !tbaa !2
  %216 = icmp eq i16 %215, 20
  br i1 %216, label %b3, label %b77
}

define cc 1000 void @ACTIONS() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 150), !tbaa !4
  %1 = icmp eq i16 %0, 1
  br i1 %1, label %b8, label %b14

b8:
  %2 = load i16, ptr @"PA%", !tbaa !2
  %3 = add i16 %2, 1
  store i16 %3, ptr @"PA%", !tbaa !2
  %4 = icmp sgt i16 %3, 360
  br i1 %4, label %b10, label %b14

b10:
  %5 = add nsw i16 %2, -359
  store i16 %5, ptr @"PA%", !tbaa !2
  br label %b14

b14:
  %6 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 154), !tbaa !4
  %7 = icmp eq i16 %6, 1
  br i1 %7, label %b15, label %b21

b15:
  %8 = load i16, ptr @"PA%", !tbaa !2
  %9 = add i16 %8, -1
  store i16 %9, ptr @"PA%", !tbaa !2
  %10 = icmp slt i16 %9, 0
  br i1 %10, label %b17, label %b21

b17:
  %11 = add nsw i16 %8, 359
  store i16 %11, ptr @"PA%", !tbaa !2
  br label %b21

b21:
  %12 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 144), !tbaa !4
  %13 = icmp eq i16 %12, 1
  br i1 %13, label %b22, label %b35

b22:
  %14 = load i16, ptr @"PA%", !tbaa !2
  %15 = sitofp i16 %14 to float
  %16 = fdiv float %15, 0x404CA66660000000
  %17 = tail call float @llvm.fabs.f32(float %16)
  %18 = fcmp ogt float %17, 0x41E0000000000000
  br i1 %18, label %b24, label %b27, !prof !83

b24:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b27:
  %19 = tail call float @llvm.cos.f32(float %16)
  %20 = load i16, ptr @"PS%", !tbaa !2
  %21 = sitofp i16 %20 to float
  %22 = fmul float %19, %21
  %23 = tail call i16 @llvm.lrint.i16.f32(float %22)
  %24 = tail call float @llvm.sin.f32(float %16)
  %25 = fmul float %24, %21
  %26 = tail call i16 @llvm.lrint.i16.f32(float %25)
  %27 = load i16, ptr @"PX%", !tbaa !2
  %28 = add i16 %23, %27
  store i16 %28, ptr @"PX%", !tbaa !2
  %29 = load i16, ptr @"PY%", !tbaa !2
  %30 = sdiv i16 %29, 64
  %31 = getelementptr inbounds [2 x i8], ptr @"MUL32%", i16 %30
  %32 = load i16, ptr %31, !tbaa !4
  %33 = sdiv i16 %28, 64
  %34 = getelementptr [2 x i8], ptr @"CD%", i16 %32
  %35 = getelementptr [2 x i8], ptr %34, i16 %33
  %36 = load i16, ptr %35, !tbaa !4
  %37 = icmp eq i16 %36, 1
  br i1 %37, label %b28, label %b30

b28:
  store i16 %27, ptr @"PX%", !tbaa !2
  %38 = sdiv i16 %27, 64
  br label %b30

b30:
  %39 = phi i16 [ %33, %b27 ], [ %38, %b28 ]
  %40 = sub i16 %29, %26
  store i16 %40, ptr @"PY%", !tbaa !2
  %41 = sdiv i16 %40, 64
  %42 = getelementptr inbounds [2 x i8], ptr @"MUL32%", i16 %41
  %43 = load i16, ptr %42, !tbaa !4
  %44 = getelementptr [2 x i8], ptr @"CD%", i16 %43
  %45 = getelementptr [2 x i8], ptr %44, i16 %39
  %46 = load i16, ptr %45, !tbaa !4
  %47 = icmp eq i16 %46, 1
  %spec.store.select = select i1 %47, i16 %29, i16 %40
  store i16 %spec.store.select, ptr @"PY%"
  br label %b35

b35:
  %48 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 160), !tbaa !4
  %49 = icmp eq i16 %48, 1
  br i1 %49, label %b36, label %b49

b36:
  %50 = load i16, ptr @"PA%", !tbaa !2
  %51 = sitofp i16 %50 to float
  %52 = fdiv float %51, 0x404CA66660000000
  %53 = tail call float @llvm.fabs.f32(float %52)
  %54 = fcmp ogt float %53, 0x41E0000000000000
  br i1 %54, label %b38, label %b41, !prof !83

b38:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b41:
  %55 = tail call float @llvm.cos.f32(float %52)
  %56 = load i16, ptr @"PS%", !tbaa !2
  %57 = sitofp i16 %56 to float
  %58 = fmul float %55, %57
  %59 = tail call i16 @llvm.lrint.i16.f32(float %58)
  %60 = tail call float @llvm.sin.f32(float %52)
  %61 = fmul float %60, %57
  %62 = tail call i16 @llvm.lrint.i16.f32(float %61)
  %63 = load i16, ptr @"PX%", !tbaa !2
  %64 = sub i16 %63, %59
  store i16 %64, ptr @"PX%", !tbaa !2
  %65 = load i16, ptr @"PY%", !tbaa !2
  %66 = sdiv i16 %65, 64
  %67 = getelementptr inbounds [2 x i8], ptr @"MUL32%", i16 %66
  %68 = load i16, ptr %67, !tbaa !4
  %69 = sdiv i16 %64, 64
  %70 = getelementptr [2 x i8], ptr @"CD%", i16 %68
  %71 = getelementptr [2 x i8], ptr %70, i16 %69
  %72 = load i16, ptr %71, !tbaa !4
  %73 = icmp eq i16 %72, 1
  br i1 %73, label %b42, label %b44

b42:
  store i16 %63, ptr @"PX%", !tbaa !2
  %74 = sdiv i16 %63, 64
  br label %b44

b44:
  %75 = phi i16 [ %69, %b41 ], [ %74, %b42 ]
  %76 = add i16 %65, %62
  store i16 %76, ptr @"PY%", !tbaa !2
  %77 = sdiv i16 %76, 64
  %78 = getelementptr inbounds [2 x i8], ptr @"MUL32%", i16 %77
  %79 = load i16, ptr %78, !tbaa !4
  %80 = getelementptr [2 x i8], ptr @"CD%", i16 %79
  %81 = getelementptr [2 x i8], ptr %80, i16 %75
  %82 = load i16, ptr %81, !tbaa !4
  %83 = icmp eq i16 %82, 1
  %spec.store.select1 = select i1 %83, i16 %65, i16 %76
  store i16 %spec.store.select1, ptr @"PY%"
  br label %b49

b49:
  %84 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 30), !tbaa !4
  %85 = icmp eq i16 %84, 1
  br i1 %85, label %b50, label %b56

b50:
  %86 = load i16, ptr @"MAP%", !tbaa !2
  %87 = icmp eq i16 %86, 0
  %88 = zext i1 %87 to i16
  store i16 %88, ptr @"MAP%", !tbaa !2
  br label %b56

b56:
  %89 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 2), !tbaa !4
  %90 = icmp eq i16 %89, 1
  br i1 %90, label %b57, label %91, !prof !83

91:
  br label %b60

b57:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b60:
  %92 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %93 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %92, ptr @$string95)
  %94 = icmp ne i16 %93, 0
  br i1 %94, label %b60, label %b62

b62:
  ret void
}

define cc 1000 void @ACTIONS3D() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = alloca float
  %1 = alloca float
  %2 = alloca float
  %3 = alloca [4 x i8]
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca [4 x i8]
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca i16
  %21 = alloca i16
  %22 = alloca i16
  %23 = alloca i16
  %24 = alloca i16
  %25 = alloca i16
  %26 = alloca i16
  %27 = alloca i16
  %28 = alloca i16
  %29 = alloca i16
  %30 = alloca i16
  %31 = alloca i16
  %32 = alloca i16
  %33 = alloca i16
  %34 = alloca i16
  %35 = alloca i16
  %36 = alloca i16
  %37 = alloca i16
  %38 = alloca i16
  %39 = alloca i16
  %40 = alloca i16
  %41 = alloca i16
  %42 = alloca i16
  %43 = alloca i16
  %44 = alloca i16
  %45 = alloca i16
  %46 = alloca i16
  %47 = alloca i16
  %48 = alloca i16
  %49 = alloca i16
  %50 = alloca i16
  %51 = alloca i16
  %52 = alloca i16
  %53 = alloca [4 x i8]
  %54 = alloca [4 x i8]
  %55 = alloca [4 x i8]
  store float 0.000000e+00, ptr %0
  store float 0.000000e+00, ptr %1
  store float 0.000000e+00, ptr %2
  call void @llvm.memset.p0.i16(ptr nonnull %3, i8 0, i16 4, i1 false)
  store i16 0, ptr %4
  store i16 0, ptr %5
  store i16 0, ptr %6
  store i16 0, ptr %7
  store i16 0, ptr %8
  store i16 0, ptr %9
  store i16 0, ptr %10
  store i16 0, ptr %11
  call void @llvm.memset.p0.i16(ptr nonnull %12, i8 0, i16 4, i1 false)
  store i16 0, ptr %13
  store i16 0, ptr %14
  store i16 0, ptr %15
  store i16 0, ptr %16
  store i16 0, ptr %17
  store i16 0, ptr %18
  store i16 0, ptr %19
  store i16 0, ptr %20
  store i16 0, ptr %21
  store i16 0, ptr %22
  store i16 0, ptr %23
  store i16 0, ptr %24
  store i16 0, ptr %25
  store i16 0, ptr %26
  store i16 0, ptr %27
  store i16 0, ptr %28
  store i16 0, ptr %29
  store i16 0, ptr %30
  store i16 0, ptr %31
  store i16 0, ptr %32
  store i16 0, ptr %33
  store i16 0, ptr %34
  store i16 0, ptr %35
  store i16 0, ptr %36
  store i16 0, ptr %37
  store i16 0, ptr %38
  store i16 0, ptr %39
  store i16 0, ptr %40
  store i16 0, ptr %41
  store i16 0, ptr %42
  store i16 0, ptr %43
  store i16 0, ptr %44
  store i16 0, ptr %45
  store i16 0, ptr %46
  store i16 0, ptr %47
  store i16 0, ptr %48
  store i16 0, ptr %49
  store i16 0, ptr %50
  store i16 0, ptr %51
  store i16 0, ptr %52
  call void @llvm.memset.p0.i16(ptr nonnull %53, i8 0, i16 4, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %54, i8 0, i16 4, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %55, i8 0, i16 4, i1 false)
  store i16 0, ptr @"K%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string97, ptr @GI$)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string98, ptr @GG$)
  store float 0.000000e+00, ptr @"XP!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YP!", align 4, !tbaa !2
  store float 8.000000e+02, ptr @"ZP!", align 4, !tbaa !2
  %56 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %57 = inttoptr i16 %56 to ptr addrspace(2), !llrm.descriptor !86
  %58 = addrspacecast ptr addrspace(2) %57 to ptr addrspace(1)
  %59 = getelementptr i8, ptr addrspace(1) %58, i16 2
  store i16 100, ptr addrspace(1) %59, !tbaa !18
  %60 = getelementptr i8, ptr addrspace(1) %58, i16 4
  store i16 200, ptr addrspace(1) %60, !tbaa !18
  %61 = getelementptr i8, ptr addrspace(1) %58, i16 6
  store i16 600, ptr addrspace(1) %61, !tbaa !18
  %62 = getelementptr i8, ptr addrspace(1) %58, i16 8
  store i16 800, ptr addrspace(1) %62, !tbaa !18
  %63 = getelementptr i8, ptr addrspace(1) %58, i16 10
  store i16 300, ptr addrspace(1) %63, !tbaa !18
  %64 = getelementptr i8, ptr addrspace(1) %58, i16 12
  store i16 300, ptr addrspace(1) %64, !tbaa !18
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$COLR(i16 1, i16 255, i16 2)
  store i16 -24576, ptr @b$seg, !tbaa !2
  store float 0.000000e+00, ptr @"XC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"ZC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"RXC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"RYC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"RZC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string100, ptr nonnull %55)
  call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr nonnull %55, i16 2, i16 -1, i16 32)
  store i16 0, ptr @"K%", !tbaa !2
  %65 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr %65, ptr nonnull %54)
  %66 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %54, ptr @$string101)
  %67 = icmp eq i16 %66, 0
  br i1 %67, label %b6, label %68, !prof !115

68:
  br label %b8

b2:
  store i16 0, ptr @"FILEI%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 2, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %55)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %54)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %53)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %12)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %3)
  ret void

b6:
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

b8:
  call cc 1000 addrspace(1) void @LOAD3DRECORD()
  %data = load ptr, ptr getelementptr (i8, ptr @GG$, i16 2)
  %byte = load i8, ptr %data
  %69 = icmp eq i8 %byte, 0
  %70 = select i1 %69, ptr @$string102, ptr @GG$
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr %70, ptr nonnull %53)
  %71 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string103)
  %72 = icmp eq i16 %71, 0
  %73 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string104)
  %74 = icmp eq i16 %73, 0
  %75 = or i1 %72, %74
  br i1 %75, label %76, label %77

76:
  store i16 0, ptr %52, !tbaa !2
  store i16 255, ptr %51, !tbaa !2
  store i16 0, ptr %50, !tbaa !2
  store i16 0, ptr %49, !tbaa !2
  store i16 0, ptr %48, !tbaa !2
  store i16 63, ptr %47, !tbaa !2
  store i16 63, ptr %46, !tbaa !2
  store i16 63, ptr %45, !tbaa !2
  br label %b14

77:
  %78 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string106)
  %79 = icmp eq i16 %78, 0
  %80 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string107)
  %81 = icmp eq i16 %80, 0
  %82 = or i1 %79, %81
  br i1 %82, label %83, label %89

83:
  store i16 0, ptr %44, !tbaa !2
  store i16 255, ptr %43, !tbaa !2
  store i16 0, ptr %42, !tbaa !2
  store i16 0, ptr %41, !tbaa !2
  store i16 0, ptr %40, !tbaa !2
  store i16 63, ptr %39, !tbaa !2
  store i16 47, ptr %38, !tbaa !2
  store i16 15, ptr %37, !tbaa !2
  br label %b17

b14:
  call cc 1000 addrspace(1) void @SETPAL(ptr %52, ptr %51, ptr %50, ptr %49, ptr %48, ptr %47, ptr %46, ptr %45)
  store i16 1, ptr @"OBJ%", !tbaa !2
  call cc 1000 addrspace(1) void @CREATEOBJECT(ptr @"OBJ%")
  store i16 64, ptr @"NDTSO%", !tbaa !2
  store i16 64, ptr @"NDTS%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string105, ptr nonnull %53)
  %84 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string103)
  %85 = icmp eq i16 %84, 0
  %86 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string104)
  %87 = icmp eq i16 %86, 0
  %88 = or i1 %85, %87
  br i1 %88, label %b14, label %77

89:
  %90 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string109)
  %91 = icmp eq i16 %90, 0
  %92 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string110)
  %93 = icmp eq i16 %92, 0
  %94 = or i1 %91, %93
  br i1 %94, label %95, label %101

95:
  store i16 0, ptr %36, !tbaa !2
  store i16 255, ptr %35, !tbaa !2
  store i16 0, ptr %34, !tbaa !2
  store i16 0, ptr %33, !tbaa !2
  store i16 0, ptr %32, !tbaa !2
  store i16 31, ptr %31, !tbaa !2
  store i16 63, ptr %30, !tbaa !2
  store i16 47, ptr %29, !tbaa !2
  br label %b20

b17:
  call cc 1000 addrspace(1) void @SETPAL(ptr %44, ptr %43, ptr %42, ptr %41, ptr %40, ptr %39, ptr %38, ptr %37)
  store i16 2, ptr @"OBJ%", !tbaa !2
  call cc 1000 addrspace(1) void @CREATEOBJECT(ptr @"OBJ%")
  store i16 256, ptr @"NDTSO%", !tbaa !2
  store i16 256, ptr @"NDTS%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string108, ptr nonnull %53)
  %96 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string106)
  %97 = icmp eq i16 %96, 0
  %98 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string107)
  %99 = icmp eq i16 %98, 0
  %100 = or i1 %97, %99
  br i1 %100, label %b17, label %89

101:
  %102 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string112)
  %103 = icmp eq i16 %102, 0
  %104 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string113)
  %105 = icmp eq i16 %104, 0
  %106 = or i1 %103, %105
  br i1 %106, label %107, label %113

107:
  store i16 0, ptr %28, !tbaa !2
  store i16 255, ptr %27, !tbaa !2
  store i16 0, ptr %26, !tbaa !2
  store i16 0, ptr %25, !tbaa !2
  store i16 0, ptr %24, !tbaa !2
  store i16 15, ptr %23, !tbaa !2
  store i16 31, ptr %22, !tbaa !2
  store i16 63, ptr %21, !tbaa !2
  br label %b23

b20:
  call cc 1000 addrspace(1) void @SETPAL(ptr %36, ptr %35, ptr %34, ptr %33, ptr %32, ptr %31, ptr %30, ptr %29)
  store i16 3, ptr @"OBJ%", !tbaa !2
  call cc 1000 addrspace(1) void @CREATEOBJECT(ptr @"OBJ%")
  store i16 512, ptr @"NDTSO%", !tbaa !2
  store i16 512, ptr @"NDTS%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string111, ptr nonnull %53)
  %108 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string109)
  %109 = icmp eq i16 %108, 0
  %110 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string110)
  %111 = icmp eq i16 %110, 0
  %112 = or i1 %109, %111
  br i1 %112, label %b20, label %101

113:
  %114 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string115)
  %115 = icmp eq i16 %114, 0
  %116 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string116)
  %117 = icmp eq i16 %116, 0
  %118 = or i1 %115, %117
  br i1 %118, label %119, label %125

119:
  store i16 0, ptr %20, !tbaa !2
  store i16 255, ptr %19, !tbaa !2
  store i16 0, ptr %18, !tbaa !2
  store i16 0, ptr %17, !tbaa !2
  store i16 0, ptr %16, !tbaa !2
  store i16 0, ptr %15, !tbaa !2
  store i16 63, ptr %14, !tbaa !2
  store i16 63, ptr %13, !tbaa !2
  br label %b26

b23:
  call cc 1000 addrspace(1) void @SETPAL(ptr %28, ptr %27, ptr %26, ptr %25, ptr %24, ptr %23, ptr %22, ptr %21)
  store i16 4, ptr @"OBJ%", !tbaa !2
  call cc 1000 addrspace(1) void @CREATEOBJECT(ptr @"OBJ%")
  store i16 64, ptr @"NDTSO%", !tbaa !2
  store i16 0, ptr @"NDTS%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string114, ptr nonnull %53)
  %120 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string112)
  %121 = icmp eq i16 %120, 0
  %122 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string113)
  %123 = icmp eq i16 %122, 0
  %124 = or i1 %121, %123
  br i1 %124, label %b23, label %113

125:
  %126 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string119)
  %127 = icmp eq i16 %126, 0
  %128 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string120)
  %129 = icmp eq i16 %128, 0
  %130 = or i1 %127, %129
  br i1 %130, label %131, label %137

131:
  store i16 0, ptr %11, !tbaa !2
  store i16 255, ptr %10, !tbaa !2
  store i16 0, ptr %9, !tbaa !2
  store i16 0, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 63, ptr %6, !tbaa !2
  store i16 31, ptr %5, !tbaa !2
  store i16 47, ptr %4, !tbaa !2
  br label %b29

b26:
  call cc 1000 addrspace(1) void @SETPAL(ptr %20, ptr %19, ptr %18, ptr %17, ptr %16, ptr %15, ptr %14, ptr %13)
  store i16 5, ptr @"OBJ%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string117, ptr nonnull %12)
  call cc 1000 addrspace(1) void @LOADOBJECT(ptr %12)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %12)
  store i16 0, ptr @"NDTSO%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string118, ptr nonnull %53)
  %132 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string115)
  %133 = icmp eq i16 %132, 0
  %134 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string116)
  %135 = icmp eq i16 %134, 0
  %136 = or i1 %133, %135
  br i1 %136, label %b26, label %125

137:
  %138 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string123)
  %139 = icmp eq i16 %138, 0
  %140 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string124)
  %141 = icmp eq i16 %140, 0
  %142 = or i1 %139, %141
  br i1 %142, label %143, label %149

143:
  br label %157

b29:
  call cc 1000 addrspace(1) void @SETPAL(ptr %11, ptr %10, ptr %9, ptr %8, ptr %7, ptr %6, ptr %5, ptr %4)
  store i16 6, ptr @"OBJ%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string121, ptr nonnull %3)
  call cc 1000 addrspace(1) void @LOADOBJECT(ptr %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %3)
  store i16 0, ptr @"NDTSO%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string122, ptr nonnull %53)
  %144 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string119)
  %145 = icmp eq i16 %144, 0
  %146 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string120)
  %147 = icmp eq i16 %146, 0
  %148 = or i1 %145, %147
  br i1 %148, label %b29, label %137

149:
  %150 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string126)
  %151 = icmp eq i16 %150, 0
  %152 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string127)
  %153 = icmp eq i16 %152, 0
  %154 = or i1 %151, %153
  br i1 %154, label %155, label %181

155:
  %156 = load i16, ptr @"NDTSO%", !tbaa !2
  br label %b38

157:
  %158 = phi i16 [ 0, %143 ], [ %170, %169 ], [ 0, %b36 ]
  %159 = mul nuw nsw i16 %158, 20
  %160 = add nuw nsw i16 %159, -24576
  store i16 %160, ptr @b$seg, !tbaa !2
  br label %161

161:
  %162 = phi i16 [ %math, %161 ], [ -320, %157 ]
  %163 = load i16, ptr @b$seg, !tbaa !2
  %164 = inttoptr i16 %163 to ptr addrspace(2)
  %165 = addrspacecast ptr addrspace(2) %164 to ptr addrspace(1)
  %166 = getelementptr i8, ptr addrspace(1) %165, i16 %162
  %167 = getelementptr i8, ptr addrspace(1) %166, i16 320
  store volatile i8 0, ptr addrspace(1) %167
  %168 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %162, i16 1)
  %math = extractvalue { i16, i1 } %168, 0
  %ov = extractvalue { i16, i1 } %168, 1
  br i1 %ov, label %169, label %161

169:
  %170 = add nuw nsw i16 %158, 1
  %exitcond11 = icmp eq i16 %170, 200
  br i1 %exitcond11, label %171, label %157

171:
  store i16 -24576, ptr @b$seg, !tbaa !2
  %172 = load i16, ptr @"NDTS%", !tbaa !2
  %173 = load i16, ptr @"NDTSO%", !tbaa !2
  %174 = sub i16 %172, %173
  %175 = icmp sgt i16 %174, 0
  br i1 %175, label %b34, label %b36

b34:
  store i16 %174, ptr @"NDTS%", !tbaa !2
  br label %b36

b36:
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string125, ptr nonnull %53)
  %176 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string123)
  %177 = icmp eq i16 %176, 0
  %178 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string124)
  %179 = icmp eq i16 %178, 0
  %180 = or i1 %177, %179
  br i1 %180, label %157, label %149

181:
  %182 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string129)
  %183 = icmp eq i16 %182, 0
  %184 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string130)
  %185 = icmp eq i16 %184, 0
  %186 = or i1 %183, %185
  br i1 %186, label %187, label %196

187:
  store float 0.000000e+00, ptr @"XC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"ZC!", align 4, !tbaa !2
  br label %b44

b38:
  %188 = load i16, ptr @"NDTS%", !tbaa !2
  %189 = add i16 %156, %188
  %190 = icmp slt i16 %189, 4096
  br i1 %190, label %b40, label %b42

b40:
  store i16 %189, ptr @"NDTS%", !tbaa !2
  br label %b42

b42:
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string128, ptr nonnull %53)
  %191 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string126)
  %192 = icmp eq i16 %191, 0
  %193 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string127)
  %194 = icmp eq i16 %193, 0
  %195 = or i1 %192, %194
  br i1 %195, label %b38, label %181

196:
  %197 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string133)
  %198 = icmp eq i16 %197, 0
  %199 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string134)
  %200 = icmp eq i16 %199, 0
  %201 = or i1 %198, %200
  br i1 %201, label %202, label %220

202:
  store float 0.000000e+00, ptr @"XC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"ZC!", align 4, !tbaa !2
  br label %b47

b44:
  %203 = load i16, ptr @"OBJ%", !tbaa !2
  %204 = shl i16 %203, 1
  %205 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %206 = inttoptr i16 %205 to ptr addrspace(2), !llrm.descriptor !86
  %207 = addrspacecast ptr addrspace(2) %206 to ptr addrspace(1)
  %208 = getelementptr i8, ptr addrspace(1) %207, i16 %204
  %209 = load i16, ptr addrspace(1) %208, !tbaa !18
  %210 = sub i16 0, %209
  %211 = sitofp i16 %210 to float
  %212 = fmul float %211, 1.500000e+00
  %213 = fpround float %212 to float
  store float %213, ptr @"XP!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YP!", align 4, !tbaa !2
  %214 = sitofp i16 %209 to float
  store float %214, ptr @"ZP!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string132, ptr nonnull %53)
  %215 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string129)
  %216 = icmp eq i16 %215, 0
  %217 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string130)
  %218 = icmp eq i16 %217, 0
  %219 = or i1 %216, %218
  br i1 %219, label %b44, label %196

220:
  %221 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string136)
  %222 = icmp eq i16 %221, 0
  %223 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string137)
  %224 = icmp eq i16 %223, 0
  %225 = or i1 %222, %224
  br i1 %225, label %226, label %242

226:
  store float 0.000000e+00, ptr @"XC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"ZC!", align 4, !tbaa !2
  br label %b50

b47:
  %227 = load i16, ptr @"OBJ%", !tbaa !2
  %228 = shl i16 %227, 1
  %229 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %230 = inttoptr i16 %229 to ptr addrspace(2), !llrm.descriptor !86
  %231 = addrspacecast ptr addrspace(2) %230 to ptr addrspace(1)
  %232 = getelementptr i8, ptr addrspace(1) %231, i16 %228
  %233 = load i16, ptr addrspace(1) %232, !tbaa !18
  %234 = sitofp i16 %233 to float
  %235 = fmul float %234, 1.500000e+00
  %236 = fpround float %235 to float
  store float %236, ptr @"XP!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YP!", align 4, !tbaa !2
  store float %234, ptr @"ZP!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string135, ptr nonnull %53)
  %237 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string133)
  %238 = icmp eq i16 %237, 0
  %239 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string134)
  %240 = icmp eq i16 %239, 0
  %241 = or i1 %238, %240
  br i1 %241, label %b47, label %220

242:
  %243 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string139)
  %244 = icmp eq i16 %243, 0
  %245 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string140)
  %246 = icmp eq i16 %245, 0
  %247 = or i1 %244, %246
  br i1 %247, label %248, label %264

248:
  store float 0.000000e+00, ptr @"XC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"ZC!", align 4, !tbaa !2
  br label %b53

b50:
  store float 0.000000e+00, ptr @"XP!", align 4, !tbaa !2
  %249 = load i16, ptr @"OBJ%", !tbaa !2
  %250 = shl i16 %249, 1
  %251 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %252 = inttoptr i16 %251 to ptr addrspace(2), !llrm.descriptor !86
  %253 = addrspacecast ptr addrspace(2) %252 to ptr addrspace(1)
  %254 = getelementptr i8, ptr addrspace(1) %253, i16 %250
  %255 = load i16, ptr addrspace(1) %254, !tbaa !18
  %256 = sitofp i16 %255 to float
  %257 = fmul float %256, 1.500000e+00
  %258 = fpround float %257 to float
  store float %258, ptr @"YP!", align 4, !tbaa !2
  store float %256, ptr @"ZP!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string138, ptr nonnull %53)
  %259 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string136)
  %260 = icmp eq i16 %259, 0
  %261 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string137)
  %262 = icmp eq i16 %261, 0
  %263 = or i1 %260, %262
  br i1 %263, label %b50, label %242

264:
  %265 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string142)
  %266 = icmp eq i16 %265, 0
  %267 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string143)
  %268 = icmp eq i16 %267, 0
  %269 = or i1 %266, %268
  br i1 %269, label %271, label %270

270:
  %promoted.pre = load float, ptr @"YC!", align 4
  br label %289

271:
  store float 0.000000e+00, ptr @"XC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"ZC!", align 4, !tbaa !2
  br label %b56

b53:
  store float 0.000000e+00, ptr @"XP!", align 4, !tbaa !2
  %272 = load i16, ptr @"OBJ%", !tbaa !2
  %273 = shl i16 %272, 1
  %274 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %275 = inttoptr i16 %274 to ptr addrspace(2), !llrm.descriptor !86
  %276 = addrspacecast ptr addrspace(2) %275 to ptr addrspace(1)
  %277 = getelementptr i8, ptr addrspace(1) %276, i16 %273
  %278 = load i16, ptr addrspace(1) %277, !tbaa !18
  %279 = sub i16 0, %278
  %280 = sitofp i16 %279 to float
  %281 = fmul float %280, 1.500000e+00
  %282 = fpround float %281 to float
  store float %282, ptr @"YP!", align 4, !tbaa !2
  %283 = sitofp i16 %278 to float
  store float %283, ptr @"ZP!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string141, ptr nonnull %53)
  %284 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string139)
  %285 = icmp eq i16 %284, 0
  %286 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string140)
  %287 = icmp eq i16 %286, 0
  %288 = or i1 %285, %287
  br i1 %288, label %b53, label %264

289:
  %promoted12 = phi float [ %promoted.pre, %270 ], [ 0.000000e+00, %b56 ]
  %290 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string145)
  %291 = icmp eq i16 %290, 0
  %292 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string146)
  %293 = icmp eq i16 %292, 0
  %294 = or i1 %291, %293
  br i1 %294, label %295, label %311

295:
  br label %b59

b56:
  store float 0.000000e+00, ptr @"XP!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"YP!", align 4, !tbaa !2
  %296 = load i16, ptr @"OBJ%", !tbaa !2
  %297 = shl i16 %296, 1
  %298 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %299 = inttoptr i16 %298 to ptr addrspace(2), !llrm.descriptor !86
  %300 = addrspacecast ptr addrspace(2) %299 to ptr addrspace(1)
  %301 = getelementptr i8, ptr addrspace(1) %300, i16 %297
  %302 = load i16, ptr addrspace(1) %301, !tbaa !18
  %303 = sub i16 0, %302
  %304 = sdiv i16 %303, 2
  %305 = sitofp i16 %304 to float
  store float %305, ptr @"ZP!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string144, ptr nonnull %53)
  %306 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string142)
  %307 = icmp eq i16 %306, 0
  %308 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string143)
  %309 = icmp eq i16 %308, 0
  %310 = or i1 %307, %309
  br i1 %310, label %b56, label %289

311:
  %promoted13 = phi float [ %promoted12, %289 ], [ %320, %b59 ]
  %312 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string149)
  %313 = icmp eq i16 %312, 0
  %314 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string150)
  %315 = icmp eq i16 %314, 0
  %316 = or i1 %313, %315
  br i1 %316, label %317, label %326

317:
  br label %b62

b59:
  %318 = phi float [ %320, %b59 ], [ %promoted12, %295 ]
  %319 = fadd float %318, 0x3FB99999A0000000
  %320 = fpround float %319 to float
  store float %320, ptr @"YC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string148, ptr nonnull %53)
  %321 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string145)
  %322 = icmp eq i16 %321, 0
  %323 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string146)
  %324 = icmp eq i16 %323, 0
  %325 = or i1 %322, %324
  br i1 %325, label %b59, label %311

326:
  %promoted2 = load float, ptr @"XC!", align 4
  %327 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string152)
  %328 = icmp eq i16 %327, 0
  %329 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string153)
  %330 = icmp eq i16 %329, 0
  %331 = or i1 %328, %330
  br i1 %331, label %332, label %341

332:
  br label %b65

b62:
  %333 = phi float [ %335, %b62 ], [ %promoted13, %317 ]
  %334 = fadd float %333, 0xBFB99999A0000000
  %335 = fpround float %334 to float
  store float %335, ptr @"YC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string151, ptr nonnull %53)
  %336 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string149)
  %337 = icmp eq i16 %336, 0
  %338 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string150)
  %339 = icmp eq i16 %338, 0
  %340 = or i1 %337, %339
  br i1 %340, label %b62, label %326

341:
  %promoted31 = phi float [ %promoted2, %326 ], [ %350, %b65 ]
  %342 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string155)
  %343 = icmp eq i16 %342, 0
  %344 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string156)
  %345 = icmp eq i16 %344, 0
  %346 = or i1 %343, %345
  br i1 %346, label %347, label %356

347:
  br label %b68

b65:
  %348 = phi float [ %350, %b65 ], [ %promoted2, %332 ]
  %349 = fadd float %348, 0xBFB99999A0000000
  %350 = fpround float %349 to float
  store float %350, ptr @"XC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string154, ptr nonnull %53)
  %351 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string152)
  %352 = icmp eq i16 %351, 0
  %353 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string153)
  %354 = icmp eq i16 %353, 0
  %355 = or i1 %352, %354
  br i1 %355, label %b65, label %341

356:
  %promoted4 = load float, ptr @"ZC!", align 4
  %357 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string158)
  %358 = icmp eq i16 %357, 0
  br i1 %358, label %359, label %368

359:
  br label %b71

b68:
  %360 = phi float [ %362, %b68 ], [ %promoted31, %347 ]
  %361 = fadd float %360, 0x3FB99999A0000000
  %362 = fpround float %361 to float
  store float %362, ptr @"XC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string157, ptr nonnull %53)
  %363 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string155)
  %364 = icmp eq i16 %363, 0
  %365 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string156)
  %366 = icmp eq i16 %365, 0
  %367 = or i1 %364, %366
  br i1 %367, label %b68, label %356

368:
  %promoted51 = phi float [ %promoted4, %356 ], [ %377, %b71 ]
  %369 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string161)
  %370 = icmp eq i16 %369, 0
  %371 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string162)
  %372 = icmp eq i16 %371, 0
  %373 = or i1 %370, %372
  br i1 %373, label %374, label %380

374:
  br label %b74

b71:
  %375 = phi float [ %377, %b71 ], [ %promoted4, %359 ]
  %376 = fadd float %375, 2.500000e-01
  %377 = fpround float %376 to float
  store float %377, ptr @"ZC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string160, ptr nonnull %53)
  %378 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string158)
  %379 = icmp eq i16 %378, 0
  br i1 %379, label %b71, label %368

380:
  %381 = load float, ptr %2, align 2
  %382 = load float, ptr %1, align 2
  %383 = load float, ptr %0, align 2
  %384 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string164)
  %385 = icmp eq i16 %384, 0
  %386 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string165)
  %387 = icmp eq i16 %386, 0
  %388 = or i1 %385, %387
  br i1 %388, label %389, label %b79

389:
  store float 0.000000e+00, ptr @"RXC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"RYC!", align 4, !tbaa !2
  store float 0.000000e+00, ptr @"RZC!", align 4, !tbaa !2
  br label %b77

b74:
  %390 = phi float [ %392, %b74 ], [ %promoted51, %374 ]
  %391 = fadd float %390, -2.500000e-01
  %392 = fpround float %391 to float
  store float %392, ptr @"ZC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string163, ptr nonnull %53)
  %393 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string161)
  %394 = icmp eq i16 %393, 0
  %395 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string162)
  %396 = icmp eq i16 %395, 0
  %397 = or i1 %394, %396
  br i1 %397, label %b74, label %380

b77:
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string166, ptr nonnull %53)
  %398 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string164)
  %399 = icmp eq i16 %398, 0
  %400 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string165)
  %401 = icmp eq i16 %400, 0
  %402 = or i1 %399, %401
  br i1 %402, label %b77, label %b79

b79:
  %403 = phi float [ %383, %380 ], [ 0.000000e+00, %b77 ]
  %404 = phi float [ %382, %380 ], [ 0.000000e+00, %b77 ]
  %405 = phi float [ %381, %380 ], [ 0.000000e+00, %b77 ]
  store float %405, ptr %2, align 2
  store float %404, ptr %1, align 2
  store float %403, ptr %0, align 2
  %406 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string167)
  %407 = icmp eq i16 %406, 0
  %408 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string168)
  %409 = icmp eq i16 %408, 0
  %410 = or i1 %407, %409
  br i1 %410, label %b80, label %411, !prof !83

411:
  %promoted6 = load float, ptr @"RYC!", align 4
  %412 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string169)
  %413 = icmp eq i16 %412, 0
  br i1 %413, label %414, label %415

414:
  br label %b84

b80:
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

415:
  %promoted71 = phi float [ %promoted6, %411 ], [ %421, %b84 ]
  %416 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string172)
  %417 = icmp eq i16 %416, 0
  br i1 %417, label %418, label %424

418:
  br label %b87

b84:
  %419 = phi float [ %421, %b84 ], [ %promoted6, %414 ]
  %420 = fadd float %419, 0xBF747AE140000000
  %421 = fpround float %420 to float
  store float %421, ptr @"RYC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string171, ptr nonnull %53)
  %422 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string169)
  %423 = icmp eq i16 %422, 0
  br i1 %423, label %b84, label %415

424:
  %promoted8 = load float, ptr @"RXC!", align 4
  %425 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string174)
  %426 = icmp eq i16 %425, 0
  br i1 %426, label %427, label %433

427:
  br label %b90

b87:
  %428 = phi float [ %430, %b87 ], [ %promoted71, %418 ]
  %429 = fadd float %428, 0x3F747AE140000000
  %430 = fpround float %429 to float
  store float %430, ptr @"RYC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string173, ptr nonnull %53)
  %431 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string172)
  %432 = icmp eq i16 %431, 0
  br i1 %432, label %b87, label %424

433:
  %promoted91 = phi float [ %promoted8, %424 ], [ %439, %b90 ]
  %434 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string176)
  %435 = icmp eq i16 %434, 0
  br i1 %435, label %436, label %442

436:
  br label %b93

b90:
  %437 = phi float [ %439, %b90 ], [ %promoted8, %427 ]
  %438 = fadd float %437, 0xBF747AE140000000
  %439 = fpround float %438 to float
  store float %439, ptr @"RXC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string175, ptr nonnull %53)
  %440 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string174)
  %441 = icmp eq i16 %440, 0
  br i1 %441, label %b90, label %433

442:
  %promoted10 = load float, ptr @"RZC!", align 4
  %443 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string178)
  %444 = icmp eq i16 %443, 0
  br i1 %444, label %445, label %451

445:
  br label %b96

b93:
  %446 = phi float [ %448, %b93 ], [ %promoted91, %436 ]
  %447 = fadd float %446, 0x3F747AE140000000
  %448 = fpround float %447 to float
  store float %448, ptr @"RXC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string177, ptr nonnull %53)
  %449 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string176)
  %450 = icmp eq i16 %449, 0
  br i1 %450, label %b93, label %442

451:
  %promoted111 = phi float [ %promoted10, %442 ], [ %457, %b96 ]
  %452 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string180)
  %453 = icmp eq i16 %452, 0
  br i1 %453, label %454, label %460

454:
  br label %b99

b96:
  %455 = phi float [ %457, %b96 ], [ %promoted10, %445 ]
  %456 = fadd float %455, 0xBF747AE140000000
  %457 = fpround float %456 to float
  store float %457, ptr @"RZC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string179, ptr nonnull %53)
  %458 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string178)
  %459 = icmp eq i16 %458, 0
  br i1 %459, label %b96, label %451

460:
  %461 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string182)
  %462 = icmp eq i16 %461, 0
  %463 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string183)
  %464 = icmp eq i16 %463, 0
  %465 = or i1 %462, %464
  br i1 %465, label %466, label %472

466:
  br label %479

b99:
  %467 = phi float [ %469, %b99 ], [ %promoted111, %454 ]
  %468 = fadd float %467, 0x3F747AE140000000
  %469 = fpround float %468 to float
  store float %469, ptr @"RZC!", align 4, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string181, ptr nonnull %53)
  %470 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string180)
  %471 = icmp eq i16 %470, 0
  br i1 %471, label %b99, label %460

472:
  %473 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string185)
  %474 = icmp eq i16 %473, 0
  %475 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string186)
  %476 = icmp eq i16 %475, 0
  %477 = or i1 %474, %476
  br i1 %477, label %478, label %499

478:
  store i16 1, ptr @"FTYPE%", !tbaa !2
  br label %b105

479:
  %480 = phi i16 [ 0, %466 ], [ %492, %491 ], [ 0, %493 ]
  %481 = mul nuw nsw i16 %480, 20
  %482 = add nuw nsw i16 %481, -24576
  store i16 %482, ptr @b$seg, !tbaa !2
  br label %483

483:
  %484 = phi i16 [ %math1, %483 ], [ -320, %479 ]
  %485 = load i16, ptr @b$seg, !tbaa !2
  %486 = inttoptr i16 %485 to ptr addrspace(2)
  %487 = addrspacecast ptr addrspace(2) %486 to ptr addrspace(1)
  %488 = getelementptr i8, ptr addrspace(1) %487, i16 %484
  %489 = getelementptr i8, ptr addrspace(1) %488, i16 320
  store volatile i8 1, ptr addrspace(1) %489
  %490 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %484, i16 1)
  %math1 = extractvalue { i16, i1 } %490, 0
  %ov1 = extractvalue { i16, i1 } %490, 1
  br i1 %ov1, label %491, label %483

491:
  %492 = add nuw nsw i16 %480, 1
  %exitcond1 = icmp eq i16 %492, 200
  br i1 %exitcond1, label %493, label %479

493:
  store i16 -24576, ptr @b$seg, !tbaa !2
  store i16 0, ptr @"FTYPE%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string184, ptr nonnull %53)
  %494 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string182)
  %495 = icmp eq i16 %494, 0
  %496 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string183)
  %497 = icmp eq i16 %496, 0
  %498 = or i1 %495, %497
  br i1 %498, label %479, label %472

499:
  %500 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string188)
  %501 = icmp eq i16 %500, 0
  %502 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string189)
  %503 = icmp eq i16 %502, 0
  %504 = or i1 %501, %503
  br i1 %504, label %505, label %b109

505:
  store i16 2, ptr @"FTYPE%", !tbaa !2
  br label %b108

b105:
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string187, ptr nonnull %53)
  %506 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string185)
  %507 = icmp eq i16 %506, 0
  %508 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string186)
  %509 = icmp eq i16 %508, 0
  %510 = or i1 %507, %509
  br i1 %510, label %b105, label %499

b108:
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string190, ptr nonnull %53)
  %511 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string188)
  %512 = icmp eq i16 %511, 0
  %513 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %53, ptr @$string189)
  %514 = icmp eq i16 %513, 0
  %515 = or i1 %512, %514
  br i1 %515, label %b108, label %b109

b109:
  %516 = load float, ptr @"XP!", align 4, !tbaa !2
  %517 = load float, ptr @"XC!", align 4, !tbaa !2
  %518 = fadd float %516, %517
  %519 = fpround float %518 to float
  store float %519, ptr @"XP!", align 4, !tbaa !2
  %520 = load float, ptr @"YP!", align 4, !tbaa !2
  %521 = load float, ptr @"YC!", align 4, !tbaa !2
  %522 = fadd float %520, %521
  %523 = fpround float %522 to float
  store float %523, ptr @"YP!", align 4, !tbaa !2
  %524 = load float, ptr @"ZP!", align 4, !tbaa !2
  %525 = load float, ptr @"ZC!", align 4, !tbaa !2
  %526 = fadd float %524, %525
  %527 = fpround float %526 to float
  store float %527, ptr @"ZP!", align 4, !tbaa !2
  %528 = load float, ptr %2, !tbaa !2
  %529 = load float, ptr @"RXC!", align 4, !tbaa !2
  %530 = fadd float %528, %529
  %531 = fpround float %530 to float
  store float %531, ptr %2, !tbaa !2
  %532 = load float, ptr %1, !tbaa !2
  %533 = load float, ptr @"RYC!", align 4, !tbaa !2
  %534 = fadd float %532, %533
  %535 = fpround float %534 to float
  store float %535, ptr %1, !tbaa !2
  %536 = load float, ptr %0, !tbaa !2
  %537 = load float, ptr @"RZC!", align 4, !tbaa !2
  %538 = fadd float %536, %537
  %539 = fpround float %538 to float
  store float %539, ptr %0, !tbaa !2
  %540 = load i16, ptr @"OBJ%", !tbaa !2
  %541 = icmp eq i16 %540, 4
  br i1 %541, label %b110, label %b112

b110:
  call cc 1000 addrspace(1) void @ANIMATEWAVELET(ptr @"K%")
  %542 = load i16, ptr @"K%", !tbaa !2
  %543 = add i16 %542, 1
  %544 = icmp eq i16 %543, 314
  %spec.store.select = select i1 %544, i16 0, i16 %543
  store i16 %spec.store.select, ptr @"K%"
  br label %b112

b112:
  call cc 1000 addrspace(1) void @ROTATE3D(ptr %2, ptr %1, ptr %0)
  call cc 1000 addrspace(1) void @MOV3DPOS(ptr @"XP!", ptr @"YP!", ptr @"ZP!")
  call cc 1000 addrspace(1) void @TRANSLATE3D()
  call cc 1000 addrspace(1) void @OUTPUT3D()
  %545 = load i16, ptr @"FILEI%", !tbaa !2
  %546 = icmp eq i16 %545, 444
  br i1 %546, label %b2, label %b118

b118:
  %547 = load i16, ptr @"XIT%", !tbaa !2
  switch i16 %547, label %551 [
    i16 0, label %b120
    i16 1, label %b2
  ]

b120:
  %548 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %549 = icmp eq i8 %548, 1
  br i1 %549, label %b122.thread, label %b122

b122.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b122:
  %550 = icmp eq i16 %547, 1
  br i1 %550, label %b2, label %551

551:
  %552 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr %552, ptr nonnull %54)
  %553 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %54, ptr @$string101)
  %554 = icmp eq i16 %553, 0
  br i1 %554, label %b6, label %b8, !prof !114
}

define cc 1000 void @ANIMATEWAVELET(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %2 = inttoptr i16 %1 to ptr addrspace(2), !llrm.descriptor !87
  %3 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %4 = inttoptr i16 %3 to ptr addrspace(2), !llrm.descriptor !87
  %5 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %6 = inttoptr i16 %5 to ptr addrspace(2), !llrm.descriptor !87
  br label %7

7:
  %8 = phi i16 [ 0, %b1 ], [ %36, %b11 ]
  %9 = phi i16 [ 0, %b1 ], [ %33, %b11 ]
  %10 = add nsw i16 %8, -256
  %11 = getelementptr [2 x i8], ptr @"FSIN1%", i16 %8
  br label %b10

b6:
  ret void

b10:
  %12 = phi i16 [ %35, %b10 ], [ -256, %7 ]
  %13 = phi i16 [ %34, %b10 ], [ -1024, %7 ]
  %14 = phi i16 [ %9, %7 ], [ %33, %b10 ]
  %15 = addrspacecast ptr addrspace(2) %6 to ptr addrspace(1)
  %16 = addrspacecast ptr addrspace(2) %4 to ptr addrspace(1)
  %17 = addrspacecast ptr addrspace(2) %2 to ptr addrspace(1)
  %18 = shl i16 %14, 1
  %19 = getelementptr i8, ptr addrspace(1) %17, i16 %18
  store i16 %12, ptr addrspace(1) %19, !tbaa !20
  %20 = getelementptr i8, ptr addrspace(1) %16, i16 %18
  store i16 %10, ptr addrspace(1) %20, !tbaa !22
  %21 = shl i16 %14, 1
  %22 = getelementptr i8, ptr addrspace(1) %15, i16 %21
  %23 = load i16, ptr %0
  %24 = shl i16 %23, 1
  %25 = add i16 %13, %24
  %26 = getelementptr i8, ptr @"FSIN1%", i16 %25
  %27 = getelementptr i8, ptr %26, i16 1120
  %28 = load i16, ptr %27, !tbaa !4
  %29 = getelementptr [2 x i8], ptr %11, i16 %23
  %30 = getelementptr i8, ptr %29, i16 96
  %31 = load i16, ptr %30, !tbaa !4
  %32 = add i16 %31, %28
  store i16 %32, ptr addrspace(1) %22, !tbaa !24
  %33 = add i16 %14, 1
  %34 = add nsw i16 %13, 16
  %35 = add nsw i16 %12, 8
  %exitcond = icmp eq i16 %34, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %36 = add nuw nsw i16 %8, 8
  %exitcond1 = icmp eq i16 %36, 512
  br i1 %exitcond1, label %b6, label %7
}

define cc 1000 void @CLEARSCREEN(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse {
b1:
  br label %b5

b5:
  %1 = phi i16 [ 0, %b1 ], [ %13, %b11 ]
  %2 = mul nuw nsw i16 %1, 20
  %3 = add nuw nsw i16 %2, -24576
  store i16 %3, ptr @b$seg, !tbaa !2
  br label %b10

b6:
  store i16 -24576, ptr @b$seg, !tbaa !2
  ret void

b10:
  %4 = phi i16 [ %math, %b10 ], [ -320, %b5 ]
  %5 = load i16, ptr %0
  %6 = trunc i16 %5 to i8
  %7 = load i16, ptr @b$seg, !tbaa !2
  %8 = inttoptr i16 %7 to ptr addrspace(2)
  %9 = addrspacecast ptr addrspace(2) %8 to ptr addrspace(1)
  %10 = getelementptr i8, ptr addrspace(1) %9, i16 %4
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 320
  store volatile i8 %6, ptr addrspace(1) %11
  %12 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %4, i16 1)
  %math = extractvalue { i16, i1 } %12, 0
  %ov = extractvalue { i16, i1 } %12, 1
  br i1 %ov, label %b11, label %b10

b11:
  %13 = add nuw nsw i16 %1, 1
  %exitcond1 = icmp eq i16 %13, 200
  br i1 %exitcond1, label %b6, label %b5
}

define cc 1000 void @COPPER() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %0 = alloca [292 x i8]
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 18
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 36
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 54
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 72
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 90
  %6 = getelementptr inbounds nuw i8, ptr %0, i16 112
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 130
  %8 = getelementptr inbounds nuw i8, ptr %0, i16 148
  %9 = getelementptr inbounds nuw i8, ptr %0, i16 166
  %10 = getelementptr inbounds nuw i8, ptr %0, i16 184
  %11 = getelementptr inbounds nuw i8, ptr %0, i16 202
  %12 = getelementptr inbounds nuw i8, ptr %0, i16 204
  %13 = getelementptr inbounds nuw i8, ptr %0, i16 220
  %14 = getelementptr inbounds nuw i8, ptr %0, i16 238
  %15 = getelementptr inbounds nuw i8, ptr %0, i16 256
  %16 = getelementptr inbounds nuw i8, ptr %0, i16 274
  call void @llvm.memset.p0.i16(ptr align 2 %0, i8 0, i16 292, i1 false)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 2, i16 1, i16 32, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string191)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 4, i16 1, i16 2, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string192)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 5, i16 1, i16 2, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string193)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string194)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string195)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string196)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string197)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string198)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string199)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string200)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string201)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string202)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string203)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string204)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string205)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string206)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string207)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string208)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string209)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 1, i16 32, i16 2, i16 257, ptr nonnull %0)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 319, i16 2, i16 257, ptr nonnull %1)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 1, i16 32, i16 2, i16 257, ptr nonnull %2)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 1, i16 32, i16 2, i16 257, ptr nonnull %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 32, i16 2, i16 257, ptr nonnull %4)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 15, i16 0, i16 15, i16 2, i16 258, ptr nonnull %5)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 -640, i16 640, i16 2, i16 257, ptr nonnull %6)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 -640, i16 640, i16 2, i16 257, ptr nonnull %7)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 399, i16 2, i16 257, ptr nonnull %8)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 399, i16 2, i16 257, ptr nonnull %9)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 3, i16 2, i16 257, ptr nonnull %10)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 -200, i16 500, i16 2, i16 257, ptr nonnull %11)
  %17 = load i16, ptr %12, !tbaa !2
  %18 = inttoptr i16 %17 to ptr addrspace(2), !llrm.descriptor !88
  br label %b8

b3:
  call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  br label %b227

b4:
  call void @llrm.ia16.out.i8(i16 980, i8 40) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 981, i8 19) memory(inaccessiblemem: readwrite)
  call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 1, i16 2)
  call void @llrm.ia16.out.i8(i16 980, i8 40) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 981, i8 19) memory(inaccessiblemem: readwrite)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %6)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %7)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %11)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %0)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %14)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %15)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %16)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %2)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %10)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %9)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %13)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %5)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %1)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %4)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %8)
  ret void

b8:
  %19 = phi i16 [ %26, %b8 ], [ -66, %b1 ]
  %20 = phi i16 [ 0, %b1 ], [ %25, %b8 ]
  %21 = addrspacecast ptr addrspace(2) %18 to ptr addrspace(1)
  %22 = call i16 @llvm.smin.i16(i16 %20, i16 63)
  %23 = getelementptr i8, ptr addrspace(1) %21, i16 %19
  %24 = getelementptr i8, ptr addrspace(1) %23, i16 802
  store i16 %22, ptr addrspace(1) %24, !tbaa !26
  %25 = add nsw i16 %22, 2
  %26 = add nsw i16 %19, 2
  %exitcond = icmp eq i16 %26, 0
  br i1 %exitcond, label %27, label %b8

27:
  br label %b16

28:
  %29 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %30 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %29, ptr @$string210)
  %31 = icmp eq i16 %30, 0
  br i1 %31, label %32, label %b23

32:
  br label %b22

b16:
  %33 = phi i16 [ -64, %27 ], [ %40, %b16 ]
  %34 = phi i16 [ %37, %b16 ], [ 65, %27 ]
  %35 = addrspacecast ptr addrspace(2) %18 to ptr addrspace(1)
  %36 = add nsw i16 %34, -2
  %37 = call i16 @llvm.smax.i16(i16 %36, i16 0)
  %38 = getelementptr i8, ptr addrspace(1) %35, i16 %33
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 866
  store i16 %37, ptr addrspace(1) %39, !tbaa !26
  %40 = add nsw i16 %33, 2
  %exitcond1 = icmp eq i16 %40, 0
  br i1 %exitcond1, label %28, label %b16

41:
  %42 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %43 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %42, ptr @$string210)
  %44 = icmp eq i16 %43, 0
  br i1 %44, label %b22, label %b23

b22:
  %45 = phi i16 [ %46, %41 ], [ 0, %32 ]
  %46 = add i16 %45, 1
  %47 = sitofp i16 %46 to float
  %48 = fdiv float %47, 2.500000e+01
  %49 = call float @llvm.fabs.f32(float %48)
  %50 = fcmp ogt float %49, 0x41E0000000000000
  br i1 %50, label %b24, label %b25, !prof !83

b23:
  call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  call void @llrm.ia16.out.i8(i16 980, i8 19) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 981, i8 0) memory(inaccessiblemem: readwrite)
  br label %b38

b24:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b25:
  %51 = getelementptr inbounds i8, ptr %0, i16 186
  %52 = load i16, ptr %51, !tbaa !2
  %53 = inttoptr i16 %52 to ptr addrspace(2), !llrm.descriptor !88
  %54 = addrspacecast ptr addrspace(2) %53 to ptr addrspace(1)
  %55 = getelementptr i8, ptr addrspace(1) %54, i16 2
  %56 = call float @llvm.sin.f32(float %48)
  %57 = fmul float %56, 1.200000e+02
  %58 = call i16 @llvm.lrint.i16.f32(float %57)
  store i16 %58, ptr addrspace(1) %55, !tbaa !28
  %59 = fdiv float %47, 4.500000e+01
  %60 = call float @llvm.fabs.f32(float %59)
  %61 = fcmp ogt float %60, 0x41E0000000000000
  br i1 %61, label %b26, label %b27, !prof !83

b26:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b27:
  %62 = addrspacecast ptr addrspace(2) %53 to ptr addrspace(1)
  %63 = getelementptr i8, ptr addrspace(1) %62, i16 4
  %64 = call float @llvm.sin.f32(float %59)
  %65 = fmul float %64, 1.100000e+02
  %66 = call i16 @llvm.lrint.i16.f32(float %65)
  store i16 %66, ptr addrspace(1) %63, !tbaa !28
  %67 = fdiv float %47, 3.500000e+01
  %68 = call float @llvm.fabs.f32(float %67)
  %69 = fcmp ogt float %68, 0x41E0000000000000
  br i1 %69, label %b28, label %b29, !prof !83

b28:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b29:
  %70 = addrspacecast ptr addrspace(2) %53 to ptr addrspace(1)
  %71 = getelementptr i8, ptr addrspace(1) %70, i16 6
  %72 = call float @llvm.sin.f32(float %67)
  %73 = fmul float %72, 1.000000e+02
  %74 = call i16 @llvm.lrint.i16.f32(float %73)
  store i16 %74, ptr addrspace(1) %71, !tbaa !28
  %75 = getelementptr inbounds i8, ptr %0, i16 204
  %76 = load i16, ptr %75, !tbaa !2
  %77 = inttoptr i16 %76 to ptr addrspace(2), !llrm.descriptor !88
  %78 = addrspacecast ptr addrspace(2) %77 to ptr addrspace(1)
  %79 = getelementptr i8, ptr addrspace(1) %78, i16 1162
  %80 = shl i16 %74, 1
  %81 = getelementptr i8, ptr addrspace(1) %79, i16 %80
  %82 = shl i16 %66, 1
  %83 = getelementptr i8, ptr addrspace(1) %79, i16 %82
  %84 = shl i16 %58, 1
  %85 = getelementptr i8, ptr addrspace(1) %79, i16 %84
  br label %b33

b33:
  %86 = phi i16 [ %96, %b33 ], [ -762, %b29 ]
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %87 = getelementptr i8, ptr addrspace(1) %85, i16 %86
  %88 = load i16, ptr addrspace(1) %87, !tbaa !26
  %89 = trunc i16 %88 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %89) memory(inaccessiblemem: readwrite)
  %90 = getelementptr i8, ptr addrspace(1) %83, i16 %86
  %91 = load i16, ptr addrspace(1) %90, !tbaa !26
  %92 = trunc i16 %91 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %92) memory(inaccessiblemem: readwrite)
  %93 = getelementptr i8, ptr addrspace(1) %81, i16 %86
  %94 = load i16, ptr addrspace(1) %93, !tbaa !26
  %95 = trunc i16 %94 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %95) memory(inaccessiblemem: readwrite)
  %96 = add nsw i16 %86, 2
  %exitcond2 = icmp eq i16 %96, 0
  br i1 %exitcond2, label %41, label %b33

b38:
  %97 = phi i8 [ %100, %b38 ], [ 1, %b23 ]
  %98 = phi i16 [ %99, %b38 ], [ 0, %b23 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %97) memory(inaccessiblemem: readwrite)
  %tmp13 = trunc i16 %98 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp13) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %99 = add nuw nsw i16 %98, 4
  %100 = add nuw nsw i8 %97, 1
  %exitcond3 = icmp eq i16 %99, 64
  br i1 %exitcond3, label %101, label %b38

101:
  br label %b43

b43:
  %102 = phi i8 [ 17, %101 ], [ %105, %b43 ]
  %103 = phi i16 [ 0, %101 ], [ %104, %b43 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %102) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp12 = trunc i16 %103 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp12) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %104 = add nuw nsw i16 %103, 4
  %105 = add nuw nsw i8 %102, 1
  %exitcond4 = icmp eq i16 %104, 64
  br i1 %exitcond4, label %106, label %b43

106:
  br label %b48

b48:
  %107 = phi i8 [ 33, %106 ], [ %110, %b48 ]
  %108 = phi i16 [ 0, %106 ], [ %109, %b48 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %107) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp11 = trunc i16 %108 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp11) memory(inaccessiblemem: readwrite)
  %109 = add nuw nsw i16 %108, 4
  %110 = add nuw nsw i8 %107, 1
  %exitcond5 = icmp eq i16 %109, 64
  br i1 %exitcond5, label %111, label %b48

111:
  br label %b53

b53:
  %112 = phi i8 [ 49, %111 ], [ %115, %b53 ]
  %113 = phi i16 [ 0, %111 ], [ %114, %b53 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %112) memory(inaccessiblemem: readwrite)
  %tmp10 = trunc i16 %113 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp10) memory(inaccessiblemem: readwrite)
  %tmp9 = trunc i16 %113 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp9) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %114 = add nuw nsw i16 %113, 4
  %115 = add nuw nsw i8 %112, 1
  %exitcond6 = icmp eq i16 %114, 64
  br i1 %exitcond6, label %116, label %b53

116:
  br label %b58

b58:
  %117 = phi i8 [ 65, %116 ], [ %120, %b58 ]
  %118 = phi i16 [ 0, %116 ], [ %119, %b58 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %117) memory(inaccessiblemem: readwrite)
  %tmp8 = trunc i16 %118 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp8) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp7 = trunc i16 %118 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp7) memory(inaccessiblemem: readwrite)
  %119 = add nuw nsw i16 %118, 4
  %120 = add nuw nsw i8 %117, 1
  %exitcond7 = icmp eq i16 %119, 64
  br i1 %exitcond7, label %121, label %b58

121:
  br label %b63

b63:
  %122 = phi i8 [ 81, %121 ], [ %125, %b63 ]
  %123 = phi i16 [ 0, %121 ], [ %124, %b63 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %122) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp6 = trunc i16 %123 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp6) memory(inaccessiblemem: readwrite)
  %tmp5 = trunc i16 %123 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp5) memory(inaccessiblemem: readwrite)
  %124 = add nuw nsw i16 %123, 4
  %125 = add nuw nsw i8 %122, 1
  %exitcond8 = icmp eq i16 %124, 64
  br i1 %exitcond8, label %126, label %b63

126:
  br label %b68

b68:
  %127 = phi i8 [ 97, %126 ], [ %132, %b68 ]
  %128 = phi i8 [ 0, %126 ], [ %131, %b68 ]
  %129 = phi i16 [ 0, %126 ], [ %130, %b68 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %127) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 %128) memory(inaccessiblemem: readwrite)
  %tmp4 = trunc i16 %129 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp4) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %130 = add nuw nsw i16 %129, 2
  %131 = add nuw nsw i8 %128, 4
  %132 = add nuw nsw i8 %127, 1
  %exitcond9 = icmp eq i16 %130, 32
  br i1 %exitcond9, label %133, label %b68

133:
  br label %b73

134:
  %135 = getelementptr inbounds i8, ptr %0, i16 2
  %136 = load i16, ptr %135, !tbaa !2
  %137 = inttoptr i16 %136 to ptr addrspace(2), !llrm.descriptor !88
  br label %b78

b73:
  %138 = phi i8 [ 113, %133 ], [ %143, %b73 ]
  %139 = phi i8 [ 0, %133 ], [ %142, %b73 ]
  %140 = phi i16 [ 0, %133 ], [ %141, %b73 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %138) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp3 = trunc i16 %140 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp3) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 %139) memory(inaccessiblemem: readwrite)
  %141 = add nuw nsw i16 %140, 2
  %142 = add nuw nsw i8 %139, 4
  %143 = add nuw i8 %138, 1
  %exitcond10 = icmp eq i16 %141, 32
  br i1 %exitcond10, label %134, label %b73

b78:
  %144 = phi i16 [ %150, %b78 ], [ -32, %134 ]
  %145 = phi i16 [ 1, %134 ], [ %149, %b78 ]
  %146 = addrspacecast ptr addrspace(2) %137 to ptr addrspace(1)
  %147 = getelementptr i8, ptr addrspace(1) %146, i16 %144
  %148 = getelementptr i8, ptr addrspace(1) %147, i16 32
  store i16 %145, ptr addrspace(1) %148, !tbaa !30
  %149 = add nuw nsw i16 %145, 1
  %150 = add nsw i16 %144, 2
  %exitcond11 = icmp eq i16 %150, 0
  br i1 %exitcond11, label %151, label %b78

151:
  %152 = addrspacecast ptr addrspace(2) %137 to ptr addrspace(1)
  %153 = getelementptr i8, ptr addrspace(1) %152, i16 32
  br label %b83

b83:
  %154 = phi ptr addrspace(1) [ %153, %151 ], [ %157, %b83 ]
  %155 = phi i16 [ 16, %151 ], [ %156, %b83 ]
  store i16 %155, ptr addrspace(1) %154, !tbaa !30
  %156 = add nsw i16 %155, -1
  %157 = getelementptr i8, ptr addrspace(1) %154, i16 2
  %exitcond12 = icmp eq i16 %156, 0
  br i1 %exitcond12, label %158, label %b83

158:
  br label %b88

b88:
  %159 = phi i16 [ -64, %158 ], [ %189, %b88 ]
  %160 = getelementptr inbounds i8, ptr %0, i16 38
  %161 = load i16, ptr %160, !tbaa !2
  %162 = inttoptr i16 %161 to ptr addrspace(2), !llrm.descriptor !88
  %163 = addrspacecast ptr addrspace(2) %162 to ptr addrspace(1)
  %164 = getelementptr i8, ptr addrspace(1) %163, i16 %159
  %165 = getelementptr i8, ptr addrspace(1) %164, i16 64
  %166 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %167 = load float, ptr %166
  %168 = fmul float %167, 6.300000e+01
  %169 = fadd float %168, 3.200000e+01
  %170 = call float @llvm.rint.f32(float %169)
  %171 = fcmp olt float %169, %170
  %172 = sitofp i1 %171 to float
  %173 = fadd float %170, %172
  %174 = call i16 @llvm.lrint.i16.f32(float %173)
  store i16 %174, ptr addrspace(1) %165, !tbaa !32
  %175 = getelementptr inbounds i8, ptr %0, i16 56
  %176 = load i16, ptr %175, !tbaa !2
  %177 = inttoptr i16 %176 to ptr addrspace(2), !llrm.descriptor !88
  %178 = addrspacecast ptr addrspace(2) %177 to ptr addrspace(1)
  %179 = getelementptr i8, ptr addrspace(1) %178, i16 %159
  %180 = getelementptr i8, ptr addrspace(1) %179, i16 64
  %181 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %182 = load float, ptr %181
  %183 = fmul float %182, 1.270000e+02
  %184 = call float @llvm.rint.f32(float %183)
  %185 = fcmp olt float %183, %184
  %186 = sitofp i1 %185 to float
  %187 = fadd float %184, %186
  %188 = call i16 @llvm.lrint.i16.f32(float %187)
  store i16 %188, ptr addrspace(1) %180, !tbaa !34
  %189 = add nsw i16 %159, 2
  %exitcond13 = icmp eq i16 %189, 0
  br i1 %exitcond13, label %b89, label %b88

b89:
  store i16 -24576, ptr @b$seg, !tbaa !2
  %190 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %191 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %190, ptr @$string211)
  %192 = icmp eq i16 %191, 0
  br i1 %192, label %193, label %b92

193:
  br label %b91

b91:
  %194 = phi i16 [ %195, %318 ], [ 0, %193 ]
  %195 = add i16 %194, 1
  %196 = getelementptr inbounds i8, ptr %0, i16 38
  %197 = load i16, ptr %196, !tbaa !2
  %198 = inttoptr i16 %197 to ptr addrspace(2), !llrm.descriptor !88
  %199 = sitofp i16 %195 to float
  %200 = getelementptr inbounds i8, ptr %0, i16 74
  %201 = load i16, ptr %200, !tbaa !2
  %202 = inttoptr i16 %201 to ptr addrspace(2), !llrm.descriptor !88
  %203 = getelementptr inbounds i8, ptr %0, i16 56
  %204 = load i16, ptr %203, !tbaa !2
  %205 = inttoptr i16 %204 to ptr addrspace(2), !llrm.descriptor !88
  br label %b96

b92:
  %206 = phi i16 [ 0, %b89 ], [ %195, %318 ]
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %207 = getelementptr inbounds i8, ptr %0, i16 92
  %208 = load i16, ptr %207, !tbaa !2
  %209 = inttoptr i16 %208 to ptr addrspace(2), !llrm.descriptor !88
  %210 = addrspacecast ptr addrspace(2) %209 to ptr addrspace(1)
  br label %334

211:
  %212 = getelementptr inbounds i8, ptr %0, i16 20
  %213 = load i16, ptr %212, !tbaa !2
  %214 = inttoptr i16 %213 to ptr addrspace(2), !llrm.descriptor !88
  %215 = addrspacecast ptr addrspace(2) %214 to ptr addrspace(1)
  %216 = getelementptr inbounds i8, ptr %0, i16 2
  %217 = load i16, ptr %216, !tbaa !2
  %218 = inttoptr i16 %217 to ptr addrspace(2), !llrm.descriptor !88
  %219 = getelementptr i8, ptr addrspace(1) %215, i16 66
  br label %251

b96:
  %220 = phi i16 [ %246, %b99 ], [ -16, %b91 ]
  %221 = addrspacecast ptr addrspace(2) %198 to ptr addrspace(1)
  %222 = getelementptr i8, ptr addrspace(1) %221, i16 %220
  %223 = getelementptr i8, ptr addrspace(1) %222, i16 16
  %224 = load i16, ptr addrspace(1) %223, !tbaa !32
  %225 = sitofp i16 %224 to float
  %226 = fdiv float %199, %225
  %227 = call float @llvm.fabs.f32(float %226)
  %228 = fcmp ogt float %227, 0x41E0000000000000
  br i1 %228, label %b98, label %b99, !prof !83

b98:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b99:
  %229 = addrspacecast ptr addrspace(2) %205 to ptr addrspace(1)
  %230 = addrspacecast ptr addrspace(2) %202 to ptr addrspace(1)
  %231 = getelementptr i8, ptr addrspace(1) %230, i16 %220
  %232 = getelementptr i8, ptr addrspace(1) %231, i16 18
  %233 = call float @llvm.sin.f32(float %226)
  %234 = getelementptr i8, ptr addrspace(1) %229, i16 %220
  %235 = getelementptr i8, ptr addrspace(1) %234, i16 16
  %236 = load i16, ptr addrspace(1) %235, !tbaa !34
  %237 = sitofp i16 %236 to float
  %238 = fmul float %233, %237
  %239 = fadd float %238, %237
  %240 = shl i16 %236, 1
  %241 = sub i16 280, %240
  %242 = ashr exact i16 %241, 1
  %243 = sitofp i16 %242 to float
  %244 = fadd float %239, %243
  %245 = call i16 @llvm.lrint.i16.f32(float %244)
  store i16 %245, ptr addrspace(1) %232, !tbaa !36
  %246 = add nsw i16 %220, 2
  %exitcond14 = icmp eq i16 %246, 0
  br i1 %exitcond14, label %211, label %b96

247:
  %248 = load i16, ptr @b$seg, !tbaa !2
  %249 = inttoptr i16 %248 to ptr addrspace(2)
  %250 = addrspacecast ptr addrspace(2) %249 to ptr addrspace(1)
  br label %b113

251:
  %252 = phi i16 [ 1, %211 ], [ %269, %b109 ]
  %253 = addrspacecast ptr addrspace(2) %202 to ptr addrspace(1)
  %254 = shl nuw nsw i16 %252, 1
  %255 = getelementptr i8, ptr addrspace(1) %253, i16 %254
  %256 = shl nuw nsw i16 %252, 4
  %257 = add nsw i16 %256, -16
  %258 = load i16, ptr addrspace(1) %255, !tbaa !36
  %259 = shl i16 %258, 1
  %260 = getelementptr i8, ptr addrspace(1) %219, i16 %259
  br label %b108

b108:
  %261 = phi i16 [ %268, %b108 ], [ -64, %251 ]
  %262 = addrspacecast ptr addrspace(2) %218 to ptr addrspace(1)
  %263 = getelementptr i8, ptr addrspace(1) %260, i16 %261
  %264 = getelementptr i8, ptr addrspace(1) %262, i16 %261
  %265 = getelementptr i8, ptr addrspace(1) %264, i16 64
  %266 = load i16, ptr addrspace(1) %265, !tbaa !30
  %267 = add i16 %257, %266
  store i16 %267, ptr addrspace(1) %263, !tbaa !38
  %268 = add nsw i16 %261, 2
  %exitcond15 = icmp eq i16 %268, 0
  br i1 %exitcond15, label %b109, label %b108

b109:
  %269 = add nuw nsw i16 %252, 1
  %exitcond16 = icmp eq i16 %269, 9
  br i1 %exitcond16, label %247, label %251

b113:
  %270 = phi ptr addrspace(1) [ %279, %b113 ], [ %250, %247 ]
  %271 = phi i16 [ %278, %b113 ], [ -640, %247 ]
  %272 = addrspacecast ptr addrspace(2) %214 to ptr addrspace(1)
  %273 = getelementptr i8, ptr addrspace(1) %272, i16 %271
  %274 = getelementptr i8, ptr addrspace(1) %273, i16 640
  %275 = load i16, ptr addrspace(1) %274, !tbaa !38
  %276 = trunc i16 %275 to i8
  store volatile i8 %276, ptr addrspace(1) %270, !tbaa !8
  %277 = getelementptr i8, ptr addrspace(1) %270, i16 80
  store volatile i8 %276, ptr addrspace(1) %277, !tbaa !8
  %278 = add nsw i16 %271, 2
  %279 = getelementptr i8, ptr addrspace(1) %270, i16 1
  %exitcond17 = icmp eq i16 %278, 0
  br i1 %exitcond17, label %b114, label %b113

b114:
  %280 = fdiv float %199, 2.500000e+01
  %281 = call float @llvm.fabs.f32(float %280)
  %282 = fcmp ogt float %281, 0x41E0000000000000
  br i1 %282, label %b115, label %b116, !prof !83

b115:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b116:
  %283 = getelementptr inbounds i8, ptr %0, i16 186
  %284 = load i16, ptr %283, !tbaa !2
  %285 = inttoptr i16 %284 to ptr addrspace(2), !llrm.descriptor !88
  %286 = addrspacecast ptr addrspace(2) %285 to ptr addrspace(1)
  %287 = getelementptr i8, ptr addrspace(1) %286, i16 2
  %288 = call float @llvm.sin.f32(float %280)
  %289 = fmul float %288, 1.200000e+02
  %290 = call i16 @llvm.lrint.i16.f32(float %289)
  store i16 %290, ptr addrspace(1) %287, !tbaa !28
  %291 = fdiv float %199, 4.500000e+01
  %292 = call float @llvm.fabs.f32(float %291)
  %293 = fcmp ogt float %292, 0x41E0000000000000
  br i1 %293, label %b117, label %b118, !prof !83

b117:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b118:
  %294 = addrspacecast ptr addrspace(2) %285 to ptr addrspace(1)
  %295 = getelementptr i8, ptr addrspace(1) %294, i16 4
  %296 = call float @llvm.sin.f32(float %291)
  %297 = fmul float %296, 1.100000e+02
  %298 = call i16 @llvm.lrint.i16.f32(float %297)
  store i16 %298, ptr addrspace(1) %295, !tbaa !28
  %299 = fdiv float %199, 3.500000e+01
  %300 = call float @llvm.fabs.f32(float %299)
  %301 = fcmp ogt float %300, 0x41E0000000000000
  br i1 %301, label %b119, label %b120, !prof !83

b119:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b120:
  %302 = addrspacecast ptr addrspace(2) %285 to ptr addrspace(1)
  %303 = getelementptr i8, ptr addrspace(1) %302, i16 6
  %304 = call float @llvm.sin.f32(float %299)
  %305 = fmul float %304, 1.000000e+02
  %306 = call i16 @llvm.lrint.i16.f32(float %305)
  store i16 %306, ptr addrspace(1) %303, !tbaa !28
  %307 = getelementptr inbounds i8, ptr %0, i16 204
  %308 = load i16, ptr %307, !tbaa !2
  %309 = inttoptr i16 %308 to ptr addrspace(2), !llrm.descriptor !88
  %310 = addrspacecast ptr addrspace(2) %309 to ptr addrspace(1)
  %311 = getelementptr i8, ptr addrspace(1) %310, i16 1162
  %312 = shl i16 %306, 1
  %313 = getelementptr i8, ptr addrspace(1) %311, i16 %312
  %314 = shl i16 %298, 1
  %315 = getelementptr i8, ptr addrspace(1) %311, i16 %314
  %316 = shl i16 %290, 1
  %317 = getelementptr i8, ptr addrspace(1) %311, i16 %316
  br label %b124

318:
  %319 = addrspacecast ptr addrspace(2) %214 to ptr addrspace(1)
  call void @llvm.memset.p1.i16(ptr addrspace(1) align 2 %319, i8 0, i16 640, i1 false)
  %320 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %321 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %320, ptr @$string211)
  %322 = icmp eq i16 %321, 0
  br i1 %322, label %b91, label %b92

b124:
  %323 = phi i16 [ %333, %b124 ], [ -762, %b120 ]
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %324 = getelementptr i8, ptr addrspace(1) %317, i16 %323
  %325 = load i16, ptr addrspace(1) %324, !tbaa !26
  %326 = trunc i16 %325 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %326) memory(inaccessiblemem: readwrite)
  %327 = getelementptr i8, ptr addrspace(1) %315, i16 %323
  %328 = load i16, ptr addrspace(1) %327, !tbaa !26
  %329 = trunc i16 %328 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %329) memory(inaccessiblemem: readwrite)
  %330 = getelementptr i8, ptr addrspace(1) %313, i16 %323
  %331 = load i16, ptr addrspace(1) %330, !tbaa !26
  %332 = trunc i16 %331 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %332) memory(inaccessiblemem: readwrite)
  %333 = add nsw i16 %323, 2
  %exitcond18 = icmp eq i16 %333, 0
  br i1 %exitcond18, label %318, label %b124

334:
  %335 = phi ptr addrspace(1) [ %350, %b140 ], [ %210, %b92 ]
  %336 = phi i16 [ 0, %b92 ], [ %346, %b140 ]
  %337 = phi i16 [ 0, %b92 ], [ %349, %b140 ]
  %338 = trunc nuw nsw i16 %337 to i8
  %339 = shl nuw nsw i8 %338, 1
  %340 = add nuw nsw i8 %339, 33
  br label %b139

b135:
  call void @llrm.ia16.out.i8(i16 980, i8 19) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 981, i8 0) memory(inaccessiblemem: readwrite)
  br label %b144

b139:
  %341 = phi i8 [ %348, %b139 ], [ 33, %334 ]
  %342 = phi i16 [ %347, %b139 ], [ -512, %334 ]
  %343 = phi i16 [ %336, %334 ], [ %346, %b139 ]
  call void @llrm.ia16.out.i8(i16 969, i8 %340) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 %341) memory(inaccessiblemem: readwrite)
  %344 = getelementptr i8, ptr addrspace(1) %335, i16 %342
  %345 = getelementptr i8, ptr addrspace(1) %344, i16 512
  store i16 %343, ptr addrspace(1) %345, !tbaa !40
  %346 = add i16 %343, 1
  %347 = add nsw i16 %342, 32
  %348 = add nuw nsw i8 %341, 2
  %exitcond19 = icmp eq i16 %347, 0
  br i1 %exitcond19, label %b140, label %b139

b140:
  %349 = add nuw nsw i16 %337, 1
  %350 = getelementptr i8, ptr addrspace(1) %335, i16 2
  %exitcond20 = icmp eq i16 %349, 16
  br i1 %exitcond20, label %b135, label %334

b144:
  %351 = phi i16 [ %364, %b147 ], [ -2168, %b135 ]
  %352 = phi i16 [ 0, %b135 ], [ %363, %b147 ]
  %353 = uitofp nneg i16 %352 to float
  %354 = fdiv float %353, 4.500000e+01
  %355 = call float @llvm.fabs.f32(float %354)
  %356 = fcmp ogt float %355, 0x41E0000000000000
  br i1 %356, label %b146, label %b147, !prof !83

b146:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b147:
  %357 = call float @llvm.sin.f32(float %354)
  %358 = fmul float %357, 6.300000e+01
  %359 = fadd float %358, 9.200000e+01
  %360 = call i16 @llvm.lrint.i16.f32(float %359)
  %361 = getelementptr i8, ptr @"FSIN1%", i16 %351
  %362 = getelementptr i8, ptr %361, i16 2264
  store i16 %360, ptr %362, !tbaa !4
  %363 = add nuw nsw i16 %352, 1
  %364 = add nsw i16 %351, 2
  %exitcond21 = icmp eq i16 %364, 0
  br i1 %exitcond21, label %365, label %b144

365:
  br label %b151

b151:
  %366 = phi i16 [ -1916, %365 ], [ %379, %b154 ]
  %367 = phi i16 [ %378, %b154 ], [ 0, %365 ]
  %368 = uitofp nneg i16 %367 to float
  %369 = fdiv float %368, 2.500000e+01
  %370 = call float @llvm.fabs.f32(float %369)
  %371 = fcmp ogt float %370, 0x41E0000000000000
  br i1 %371, label %b153, label %b154, !prof !83

b153:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b154:
  %372 = call float @llvm.sin.f32(float %369)
  %373 = fmul float %372, 3.100000e+01
  %374 = fadd float %373, 3.100000e+01
  %375 = call i16 @llvm.lrint.i16.f32(float %374)
  %376 = getelementptr i8, ptr @"FSIN2%", i16 %366
  %377 = getelementptr i8, ptr %376, i16 3196
  store i16 %375, ptr %377, !tbaa !4
  %378 = add nuw nsw i16 %367, 1
  %379 = add nsw i16 %366, 2
  %exitcond22 = icmp eq i16 %379, 0
  br i1 %exitcond22, label %380, label %b151

380:
  br label %b158

b158:
  %381 = phi i16 [ -2686, %380 ], [ %397, %b161 ]
  %382 = phi i16 [ %396, %b161 ], [ -471, %380 ]
  %383 = sitofp i16 %382 to float
  %384 = fdiv float %383, 7.500000e+01
  %385 = call float @llvm.fabs.f32(float %384)
  %386 = fcmp ogt float %385, 0x41E0000000000000
  br i1 %386, label %b160, label %b161, !prof !83

b159:
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 15, i16 2, i16 257, ptr nonnull %13)
  %387 = getelementptr inbounds i8, ptr %0, i16 222
  %388 = load i16, ptr %387, !tbaa !2
  %389 = inttoptr i16 %388 to ptr addrspace(2), !llrm.descriptor !88
  br label %b165

b160:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b161:
  %390 = call float @llvm.sin.f32(float %384)
  %391 = fmul float %390, 9.100000e+01
  %392 = fadd float %391, 1.270000e+02
  %393 = call i16 @llvm.lrint.i16.f32(float %392)
  %394 = getelementptr i8, ptr @"FSIN3%", i16 %381
  %395 = getelementptr i8, ptr %394, i16 3024
  store i16 %393, ptr %395, !tbaa !4
  %396 = add nsw i16 %382, 1
  %397 = add nsw i16 %381, 2
  %exitcond23 = icmp eq i16 %397, 0
  br i1 %exitcond23, label %b159, label %b158

b165:
  %398 = phi i16 [ %404, %b165 ], [ 0, %b159 ]
  %399 = phi i16 [ %403, %b165 ], [ -32, %b159 ]
  %400 = addrspacecast ptr addrspace(2) %389 to ptr addrspace(1)
  %401 = getelementptr i8, ptr addrspace(1) %400, i16 %399
  %402 = getelementptr i8, ptr addrspace(1) %401, i16 32
  store i16 %398, ptr addrspace(1) %402, !tbaa !42
  %403 = add nsw i16 %399, 2
  %404 = add nuw nsw i16 %398, 16
  %exitcond24 = icmp eq i16 %403, 0
  br i1 %exitcond24, label %b166, label %b165

b166:
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 7, i16 2, i16 257, ptr nonnull %14)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 7, i16 2, i16 257, ptr nonnull %15)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 7, i16 2, i16 257, ptr nonnull %16)
  %405 = getelementptr inbounds i8, ptr %0, i16 240
  %406 = load i16, ptr %405, !tbaa !2
  %407 = inttoptr i16 %406 to ptr addrspace(2), !llrm.descriptor !88
  %408 = getelementptr inbounds i8, ptr %0, i16 258
  %409 = load i16, ptr %408, !tbaa !2
  %410 = inttoptr i16 %409 to ptr addrspace(2), !llrm.descriptor !88
  %411 = getelementptr inbounds i8, ptr %0, i16 276
  %412 = load i16, ptr %411, !tbaa !2
  %413 = inttoptr i16 %412 to ptr addrspace(2), !llrm.descriptor !88
  br label %b170

414:
  %415 = getelementptr inbounds i8, ptr %0, i16 150
  %416 = load i16, ptr %415, !tbaa !2
  %417 = inttoptr i16 %416 to ptr addrspace(2), !llrm.descriptor !88
  br label %b175

b170:
  %418 = phi i16 [ %433, %b170 ], [ 13, %b166 ]
  %419 = addrspacecast ptr addrspace(2) %413 to ptr addrspace(1)
  %420 = addrspacecast ptr addrspace(2) %410 to ptr addrspace(1)
  %421 = addrspacecast ptr addrspace(2) %407 to ptr addrspace(1)
  %422 = shl nuw nsw i16 %418, 1
  %423 = getelementptr i8, ptr addrspace(1) %421, i16 %422
  %424 = getelementptr i8, ptr addrspace(1) %423, i16 -26
  %425 = add i16 %418, -12
  store i16 %425, ptr addrspace(1) %424, !tbaa !44
  %426 = shl nuw nsw i16 %418, 1
  %427 = getelementptr i8, ptr addrspace(1) %420, i16 %426
  %428 = getelementptr i8, ptr addrspace(1) %427, i16 -26
  %429 = add i16 %418, -6
  store i16 %429, ptr addrspace(1) %428, !tbaa !46
  %430 = shl nuw nsw i16 %418, 1
  %431 = getelementptr i8, ptr addrspace(1) %419, i16 %430
  %432 = getelementptr i8, ptr addrspace(1) %431, i16 -26
  store i16 %418, ptr addrspace(1) %432, !tbaa !48
  %433 = add nuw nsw i16 %418, 1
  %exitcond25 = icmp eq i16 %433, 19
  br i1 %exitcond25, label %414, label %b170

434:
  %435 = getelementptr inbounds i8, ptr %0, i16 168
  %436 = load i16, ptr %435, !tbaa !2
  %437 = inttoptr i16 %436 to ptr addrspace(2), !llrm.descriptor !88
  br label %b180

b175:
  %438 = phi i16 [ %441, %b175 ], [ 0, %414 ]
  %439 = addrspacecast ptr addrspace(2) %417 to ptr addrspace(1)
  %440 = getelementptr i8, ptr addrspace(1) %439, i16 %438
  store i16 %438, ptr addrspace(1) %440, !tbaa !50
  %441 = add nuw nsw i16 %438, 2
  %exitcond26 = icmp eq i16 %441, 800
  br i1 %exitcond26, label %434, label %b175

442:
  %443 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %444 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %443, ptr @$string213)
  %445 = icmp eq i16 %444, 0
  br i1 %445, label %446, label %b3

446:
  %447 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 1
  %448 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 1
  br label %b183

b180:
  %449 = phi i16 [ %455, %b180 ], [ -800, %434 ]
  %IV.S. = phi float [ 0.000000e+00, %434 ], [ %IV.S.next., %b180 ]
  %450 = addrspacecast ptr addrspace(2) %437 to ptr addrspace(1)
  %451 = fdiv float %IV.S., 0x40199999A0000000
  %452 = call i16 @llvm.lrint.i16.f32(float %451)
  %453 = getelementptr i8, ptr addrspace(1) %450, i16 %449
  %454 = getelementptr i8, ptr addrspace(1) %453, i16 800
  store i16 %452, ptr addrspace(1) %454, !tbaa !52
  %IV.S.next. = fadd float %IV.S., 1.000000e+00
  %455 = add nsw i16 %449, 2
  %exitcond27 = icmp eq i16 %455, 0
  br i1 %exitcond27, label %442, label %b180

456:
  %457 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %458 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %457, ptr @$string213)
  %459 = icmp eq i16 %458, 0
  br i1 %459, label %b183, label %b3

b183:
  %460 = phi i16 [ %spec.store.select4, %456 ], [ 0, %446 ]
  %461 = phi i16 [ %spec.store.select3, %456 ], [ 0, %446 ]
  %462 = phi i16 [ %spec.store.select2, %456 ], [ %206, %446 ]
  %463 = phi i16 [ %481, %456 ], [ 0, %446 ]
  %464 = phi i16 [ %471, %456 ], [ 0, %446 ]
  %465 = add i16 %462, 3
  %466 = icmp sgt i16 %465, 282
  %spec.store.select2 = select i1 %466, i16 0, i16 %465
  %467 = add i16 %461, 2
  %468 = icmp sgt i16 %467, 156
  %spec.store.select3 = select i1 %468, i16 0, i16 %467
  %469 = add i16 %460, 1
  %470 = icmp sgt i16 %469, 470
  %spec.store.select4 = select i1 %470, i16 0, i16 %469
  %471 = add i16 %464, 1
  %472 = icmp slt i16 %471, 400
  %473 = icmp slt i16 %463, 395
  %474 = and i1 %472, %473
  %475 = zext i1 %474 to i16
  %476 = add i16 %463, %475
  %477 = icmp sgt i16 %471, 1200
  %478 = icmp ne i16 %476, 0
  %479 = and i1 %477, %478
  %480 = sext i1 %479 to i16
  %481 = add i16 %476, %480
  %482 = icmp eq i16 %481, 0
  br i1 %482, label %b3, label %b202

b202:
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  store i16 -24576, ptr @b$seg, !tbaa !2
  %invariant.gep1 = getelementptr [2 x i8], ptr @"FSIN2%", i16 %spec.store.select3
  %invariant.gep3 = getelementptr [2 x i8], ptr @"FSIN1%", i16 %spec.store.select2
  %483 = icmp slt i16 %481, 0
  br i1 %483, label %484, label %485

484:
  br label %b217

485:
  %486 = getelementptr inbounds i8, ptr %0, i16 150
  %487 = load i16, ptr %486, !tbaa !2
  %488 = inttoptr i16 %487 to ptr addrspace(2), !llrm.descriptor !88
  %489 = getelementptr inbounds i8, ptr %0, i16 114
  %490 = load i16, ptr %489, !tbaa !2
  %491 = inttoptr i16 %490 to ptr addrspace(2), !llrm.descriptor !88
  %492 = addrspacecast ptr addrspace(2) %491 to ptr addrspace(1)
  %493 = getelementptr inbounds i8, ptr %0, i16 132
  %494 = load i16, ptr %493, !tbaa !2
  %495 = inttoptr i16 %494 to ptr addrspace(2), !llrm.descriptor !88
  %496 = addrspacecast ptr addrspace(2) %495 to ptr addrspace(1)
  %497 = getelementptr inbounds i8, ptr %0, i16 222
  %498 = load i16, ptr %497, !tbaa !2
  %499 = inttoptr i16 %498 to ptr addrspace(2), !llrm.descriptor !88
  %500 = getelementptr inbounds i8, ptr %0, i16 168
  %501 = load i16, ptr %500, !tbaa !2
  %502 = inttoptr i16 %501 to ptr addrspace(2), !llrm.descriptor !88
  %503 = add i16 %463, 1
  %504 = add i16 %503, %475
  %505 = add i16 %504, %480
  %506 = getelementptr i8, ptr addrspace(1) %492, i16 1282
  %507 = getelementptr i8, ptr addrspace(1) %496, i16 1282
  %508 = getelementptr i8, ptr addrspace(1) %496, i16 1282
  %509 = getelementptr i8, ptr addrspace(1) %492, i16 1282
  br label %b207

b207:
  %510 = phi i16 [ 0, %485 ], [ %568, %b213 ]
  %511 = addrspacecast ptr addrspace(2) %488 to ptr addrspace(1)
  %512 = shl nuw i16 %510, 1
  %513 = getelementptr i8, ptr addrspace(1) %511, i16 %512
  %514 = load i16, ptr addrspace(1) %513, !tbaa !50
  %gep1 = getelementptr [2 x i8], ptr %invariant.gep1, i16 %514
  %515 = getelementptr i8, ptr %gep1, i16 1280
  %516 = load i16, ptr %515, !tbaa !4
  %517 = sub i16 %510, %spec.store.select4
  %518 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %517
  %519 = getelementptr i8, ptr %518, i16 1280
  %520 = load i16, ptr %519, !tbaa !4
  %gep2 = getelementptr [2 x i8], ptr %invariant.gep1, i16 %510
  %521 = getelementptr i8, ptr %gep2, i16 1280
  %522 = load i16, ptr %521, !tbaa !4
  %gep3 = getelementptr [2 x i8], ptr %invariant.gep3, i16 %514
  %523 = getelementptr i8, ptr %gep3, i16 96
  %524 = load i16, ptr %523, !tbaa !4
  %525 = add i16 %524, %522
  %526 = getelementptr i8, ptr addrspace(1) %447, i16 %525
  %527 = shl i16 %525, 1
  %528 = getelementptr i8, ptr addrspace(1) %506, i16 %527
  %529 = getelementptr i8, ptr addrspace(1) %507, i16 %527
  %530 = add i16 %520, %516
  %531 = getelementptr i8, ptr addrspace(1) %448, i16 %530
  %532 = shl i16 %530, 1
  %533 = getelementptr i8, ptr addrspace(1) %508, i16 %532
  %534 = getelementptr i8, ptr addrspace(1) %509, i16 %532
  br label %b212

b212:
  %535 = phi i16 [ %557, %b212 ], [ 0, %b207 ]
  %536 = addrspacecast ptr addrspace(2) %499 to ptr addrspace(1)
  %537 = add i16 %535, 1
  %538 = shl nuw nsw i16 %535, 1
  %539 = getelementptr i8, ptr addrspace(1) %534, i16 %538
  store i16 %537, ptr addrspace(1) %539, !tbaa !54
  %540 = shl nuw nsw i16 %535, 1
  %541 = getelementptr i8, ptr addrspace(1) %529, i16 %540
  %542 = shl nuw nsw i16 %535, 1
  %543 = getelementptr i8, ptr addrspace(1) %536, i16 %542
  %544 = getelementptr i8, ptr addrspace(1) %543, i16 2
  %545 = load i16, ptr addrspace(1) %544, !tbaa !42
  store i16 %545, ptr addrspace(1) %541, !tbaa !56
  %546 = getelementptr i8, ptr addrspace(1) %533, i16 %542
  %547 = load i16, ptr addrspace(1) %546, !tbaa !56
  %548 = or i16 %547, %537
  %549 = trunc i16 %548 to i8
  %550 = getelementptr i8, ptr addrspace(1) %531, i16 %535
  store volatile i8 %549, ptr addrspace(1) %550, !tbaa !8
  %551 = shl nuw nsw i16 %535, 1
  %552 = getelementptr i8, ptr addrspace(1) %528, i16 %551
  %553 = load i16, ptr addrspace(1) %552, !tbaa !54
  %554 = or i16 %553, %545
  %555 = trunc i16 %554 to i8
  %556 = getelementptr i8, ptr addrspace(1) %526, i16 %535
  store volatile i8 %555, ptr addrspace(1) %556, !tbaa !8
  %557 = add nuw nsw i16 %535, 1
  %exitcond28 = icmp eq i16 %557, 15
  br i1 %exitcond28, label %b213, label %b212

b213:
  %558 = addrspacecast ptr addrspace(2) %502 to ptr addrspace(1)
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %559 = getelementptr i8, ptr addrspace(1) %558, i16 %512
  %560 = load i16, ptr addrspace(1) %559, !tbaa !52
  %561 = trunc i16 %560 to i8
  %562 = sub i8 63, %561
  call void @llrm.ia16.out.i8(i16 969, i8 %562) memory(inaccessiblemem: readwrite)
  %563 = sub i16 63, %560
  %564 = sitofp i16 %563 to float
  %565 = fmul float %564, 5.000000e-01
  %566 = call i16 @llvm.lrint.i16.f32(float %565)
  %567 = trunc i16 %566 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %567) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 %561) memory(inaccessiblemem: readwrite)
  %568 = add nuw i16 %510, 1
  %exitcond29 = icmp eq i16 %568, %505
  br i1 %exitcond29, label %484, label %b207

569:
  %570 = getelementptr inbounds i8, ptr %0, i16 114
  %571 = load i16, ptr %570, !tbaa !2
  %572 = inttoptr i16 %571 to ptr addrspace(2), !llrm.descriptor !88
  %573 = getelementptr inbounds i8, ptr %0, i16 132
  %574 = load i16, ptr %573, !tbaa !2
  %575 = inttoptr i16 %574 to ptr addrspace(2), !llrm.descriptor !88
  br label %b222

b217:
  %576 = phi i16 [ -320, %484 ], [ %math, %b217 ]
  %577 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 %576
  %578 = getelementptr i8, ptr addrspace(1) %577, i16 320
  store volatile i8 0, ptr addrspace(1) %578, !tbaa !8
  %579 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %576, i16 1)
  %math = extractvalue { i16, i1 } %579, 0
  %ov = extractvalue { i16, i1 } %579, 1
  br i1 %ov, label %569, label %b217

b222:
  %580 = phi i16 [ %587, %b222 ], [ -640, %569 ]
  %581 = addrspacecast ptr addrspace(2) %575 to ptr addrspace(1)
  %582 = addrspacecast ptr addrspace(2) %572 to ptr addrspace(1)
  %583 = getelementptr i8, ptr addrspace(1) %582, i16 %580
  %584 = getelementptr i8, ptr addrspace(1) %583, i16 1920
  store i16 0, ptr addrspace(1) %584, !tbaa !54
  %585 = getelementptr i8, ptr addrspace(1) %581, i16 %580
  %586 = getelementptr i8, ptr addrspace(1) %585, i16 1920
  store i16 0, ptr addrspace(1) %586, !tbaa !56
  %587 = add nsw i16 %580, 2
  %exitcond31 = icmp eq i16 %587, 0
  br i1 %exitcond31, label %456, label %b222

b227:
  %588 = phi i8 [ %591, %b227 ], [ 28, %b3 ]
  %589 = phi i16 [ 0, %b3 ], [ %590, %b227 ]
  %tmp2 = trunc i16 %589 to i8
  call void @llrm.ia16.out.i8(i16 968, i8 %tmp2) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 %588) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %590 = add nuw nsw i16 %589, 1
  %591 = add nuw nsw i8 %588, 5
  %exitcond32 = icmp eq i16 %590, 8
  br i1 %exitcond32, label %592, label %b227

592:
  br label %b232

b232:
  %593 = phi i8 [ 8, %592 ], [ %597, %b232 ]
  %594 = phi i16 [ -40, %592 ], [ %596, %b232 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %593) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %595 = add i16 %594, 68
  %tmp1 = trunc i16 %595 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp1) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %596 = add nsw i16 %594, 5
  %597 = add nuw nsw i8 %593, 1
  %exitcond33 = icmp eq i16 %596, 0
  br i1 %exitcond33, label %598, label %b232

598:
  br label %b237

b237:
  %599 = phi i8 [ 16, %598 ], [ %603, %b237 ]
  %600 = phi i16 [ -40, %598 ], [ %602, %b237 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %599) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %601 = add i16 %600, 68
  %tmp = trunc i16 %601 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %tmp) memory(inaccessiblemem: readwrite)
  %602 = add nsw i16 %600, 5
  %603 = add nuw nsw i8 %599, 1
  %exitcond34 = icmp eq i16 %602, 0
  br i1 %exitcond34, label %b238, label %b237

b238:
  call void @llrm.ia16.out.i8(i16 980, i8 19) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 981, i8 0) memory(inaccessiblemem: readwrite)
  %604 = getelementptr inbounds i8, ptr %0, i16 240
  %605 = load i16, ptr %604, !tbaa !2
  %606 = inttoptr i16 %605 to ptr addrspace(2), !llrm.descriptor !88
  %607 = getelementptr inbounds i8, ptr %0, i16 258
  %608 = load i16, ptr %607, !tbaa !2
  %609 = inttoptr i16 %608 to ptr addrspace(2), !llrm.descriptor !88
  %610 = getelementptr inbounds i8, ptr %0, i16 276
  %611 = load i16, ptr %610, !tbaa !2
  %612 = inttoptr i16 %611 to ptr addrspace(2), !llrm.descriptor !88
  br label %b242

b242:
  %613 = phi i16 [ %623, %b242 ], [ 0, %b238 ]
  %614 = phi i16 [ 0, %b238 ], [ %624, %b242 ]
  %615 = addrspacecast ptr addrspace(2) %612 to ptr addrspace(1)
  %616 = addrspacecast ptr addrspace(2) %609 to ptr addrspace(1)
  %617 = addrspacecast ptr addrspace(2) %606 to ptr addrspace(1)
  %618 = getelementptr i8, ptr addrspace(1) %617, i16 %613
  store i16 %614, ptr addrspace(1) %618, !tbaa !44
  %619 = getelementptr i8, ptr addrspace(1) %616, i16 %613
  %620 = add i16 %614, 8
  store i16 %620, ptr addrspace(1) %619, !tbaa !46
  %621 = getelementptr i8, ptr addrspace(1) %615, i16 %613
  %622 = add i16 %620, 8
  store i16 %622, ptr addrspace(1) %621, !tbaa !48
  %623 = add nuw nsw i16 %613, 2
  %624 = add i16 %622, -15
  %exitcond35 = icmp eq i16 %624, 8
  br i1 %exitcond35, label %b243, label %b242

b243:
  %625 = addrspacecast ptr addrspace(2) %606 to ptr addrspace(1)
  store i16 1, ptr addrspace(1) %625, !tbaa !44
  %626 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %627 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %626, ptr @$string214)
  %628 = icmp eq i16 %627, 0
  br i1 %628, label %629, label %b4

629:
  %630 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 -99
  br label %b245

631:
  %632 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %633 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %632, ptr @$string214)
  %634 = icmp eq i16 %633, 0
  br i1 %634, label %b245, label %b4

b245:
  %635 = phi i16 [ %spec.store.select7, %631 ], [ 0, %629 ]
  %636 = phi i16 [ %spec.store.select6, %631 ], [ 0, %629 ]
  %637 = phi i16 [ %spec.store.select5, %631 ], [ 0, %629 ]
  %638 = phi i16 [ %656, %631 ], [ 0, %629 ]
  %639 = phi i16 [ %646, %631 ], [ 0, %629 ]
  %640 = add i16 %637, 3
  %641 = icmp sgt i16 %640, 282
  %spec.store.select5 = select i1 %641, i16 0, i16 %640
  %642 = add i16 %636, 2
  %643 = icmp sgt i16 %642, 156
  %spec.store.select6 = select i1 %643, i16 0, i16 %642
  %644 = add i16 %635, 1
  %645 = icmp sgt i16 %644, 470
  %spec.store.select7 = select i1 %645, i16 0, i16 %644
  %646 = add i16 %639, 1
  %647 = icmp slt i16 %646, 400
  %648 = icmp slt i16 %638, 395
  %649 = and i1 %647, %648
  %650 = zext i1 %649 to i16
  %651 = add i16 %638, %650
  %652 = icmp sgt i16 %646, 1200
  %653 = icmp ne i16 %651, 0
  %654 = and i1 %652, %653
  %655 = sext i1 %654 to i16
  %656 = add i16 %651, %655
  %657 = icmp eq i16 %656, 0
  br i1 %657, label %b4, label %b264

b264:
  store i16 -24576, ptr @b$seg, !tbaa !2
  %invariant.gep6 = getelementptr [2 x i8], ptr @"FSIN2%", i16 %spec.store.select6
  %invariant.gep7 = getelementptr [2 x i8], ptr @"FSIN1%", i16 %spec.store.select5
  %invariant.gep8 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %spec.store.select7
  %658 = icmp slt i16 %656, 0
  br i1 %658, label %729, label %659

659:
  %660 = getelementptr inbounds i8, ptr %0, i16 150
  %661 = load i16, ptr %660, !tbaa !2
  %662 = inttoptr i16 %661 to ptr addrspace(2), !llrm.descriptor !88
  %663 = getelementptr inbounds i8, ptr %0, i16 240
  %664 = load i16, ptr %663, !tbaa !2
  %665 = inttoptr i16 %664 to ptr addrspace(2), !llrm.descriptor !88
  %666 = getelementptr inbounds i8, ptr %0, i16 258
  %667 = load i16, ptr %666, !tbaa !2
  %668 = inttoptr i16 %667 to ptr addrspace(2), !llrm.descriptor !88
  %669 = getelementptr inbounds i8, ptr %0, i16 276
  %670 = load i16, ptr %669, !tbaa !2
  %671 = inttoptr i16 %670 to ptr addrspace(2), !llrm.descriptor !88
  %672 = getelementptr inbounds i8, ptr %0, i16 168
  %673 = load i16, ptr %672, !tbaa !2
  %674 = inttoptr i16 %673 to ptr addrspace(2), !llrm.descriptor !88
  %675 = add i16 %638, 1
  %676 = add i16 %675, %650
  %677 = add i16 %676, %655
  br label %678

678:
  %679 = phi i16 [ 0, %659 ], [ %728, %b275 ]
  %680 = addrspacecast ptr addrspace(2) %662 to ptr addrspace(1)
  %681 = shl nuw i16 %679, 1
  %682 = getelementptr i8, ptr addrspace(1) %680, i16 %681
  %683 = sub i16 %679, %spec.store.select7
  %684 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %683
  %685 = getelementptr i8, ptr %684, i16 1280
  %gep6 = getelementptr [2 x i8], ptr %invariant.gep6, i16 %679
  %686 = getelementptr i8, ptr %gep6, i16 1280
  %gep7 = getelementptr [2 x i8], ptr %invariant.gep7, i16 %679
  %687 = getelementptr i8, ptr %gep7, i16 96
  %gep8 = getelementptr [2 x i8], ptr %invariant.gep8, i16 %679
  %688 = getelementptr i8, ptr %gep8, i16 1280
  %689 = load i16, ptr addrspace(1) %682, !tbaa !50
  %gep4.phi.trans.insert = getelementptr [2 x i8], ptr %invariant.gep6, i16 %689
  %.phi.trans.insert = getelementptr i8, ptr %gep4.phi.trans.insert, i16 1280
  %690 = load i16, ptr %.phi.trans.insert, !tbaa !4
  %691 = load i16, ptr %685, !tbaa !4
  %692 = load i16, ptr %686, !tbaa !4
  %gep5.phi.trans.insert = getelementptr [2 x i8], ptr %invariant.gep7, i16 %689
  %.phi.trans.insert1 = getelementptr i8, ptr %gep5.phi.trans.insert, i16 96
  %693 = load i16, ptr %.phi.trans.insert1, !tbaa !4
  %694 = load i16, ptr %687, !tbaa !4
  %695 = load i16, ptr %688, !tbaa !4
  %696 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 %692
  %697 = getelementptr i8, ptr addrspace(1) %696, i16 %693
  %698 = add i16 %694, %695
  %699 = add i16 %698, %692
  %700 = getelementptr i8, ptr addrspace(1) %630, i16 %699
  %701 = add i16 %690, %691
  %702 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 %701
  br label %b274

b274:
  %703 = phi i16 [ 0, %678 ], [ %722, %b274 ]
  %704 = addrspacecast ptr addrspace(2) %671 to ptr addrspace(1)
  %705 = addrspacecast ptr addrspace(2) %668 to ptr addrspace(1)
  %706 = addrspacecast ptr addrspace(2) %665 to ptr addrspace(1)
  %707 = shl nuw nsw i16 %703, 1
  %708 = getelementptr i8, ptr addrspace(1) %706, i16 %707
  %709 = load i16, ptr addrspace(1) %708, !tbaa !44
  %710 = trunc i16 %709 to i8
  %711 = getelementptr i8, ptr addrspace(1) %702, i16 %703
  store volatile i8 %710, ptr addrspace(1) %711, !tbaa !8
  %712 = shl nuw nsw i16 %703, 1
  %713 = getelementptr i8, ptr addrspace(1) %705, i16 %712
  %714 = load i16, ptr addrspace(1) %713, !tbaa !46
  %715 = trunc i16 %714 to i8
  %716 = getelementptr i8, ptr addrspace(1) %697, i16 %703
  store volatile i8 %715, ptr addrspace(1) %716, !tbaa !8
  %717 = shl nuw nsw i16 %703, 1
  %718 = getelementptr i8, ptr addrspace(1) %704, i16 %717
  %719 = load i16, ptr addrspace(1) %718, !tbaa !48
  %720 = trunc i16 %719 to i8
  %721 = getelementptr i8, ptr addrspace(1) %700, i16 %703
  store volatile i8 %720, ptr addrspace(1) %721, !tbaa !8
  %722 = add nuw nsw i16 %703, 1
  %exitcond36 = icmp eq i16 %722, 8
  br i1 %exitcond36, label %b275, label %b274

b275:
  %723 = addrspacecast ptr addrspace(2) %674 to ptr addrspace(1)
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %724 = getelementptr i8, ptr addrspace(1) %723, i16 %681
  %725 = load i16, ptr addrspace(1) %724, !tbaa !52
  %726 = trunc i16 %725 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %726) memory(inaccessiblemem: readwrite)
  %727 = sub i8 63, %726
  call void @llrm.ia16.out.i8(i16 969, i8 %727) memory(inaccessiblemem: readwrite)
  call void @llrm.ia16.out.i8(i16 969, i8 %727) memory(inaccessiblemem: readwrite)
  %728 = add nuw i16 %679, 1
  %exitcond37 = icmp eq i16 %728, %677
  br i1 %exitcond37, label %729, label %678

729:
  br label %b279

b279:
  %730 = phi i16 [ -320, %729 ], [ %math1, %b279 ]
  %731 = getelementptr i8, ptr addrspace(1) addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), i16 %730
  %732 = getelementptr i8, ptr addrspace(1) %731, i16 320
  store volatile i8 0, ptr addrspace(1) %732, !tbaa !8
  %733 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %730, i16 1)
  %math1 = extractvalue { i16, i1 } %733, 0
  %ov1 = extractvalue { i16, i1 } %733, 1
  br i1 %ov1, label %631, label %b279
}

define cc 1000 void @CREATEOBJECT(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  br label %1

1:
  %2 = phi i16 [ 0, %b1 ], [ %14, %13 ]
  %3 = mul nuw nsw i16 %2, 20
  %4 = add nuw nsw i16 %3, -24576
  store i16 %4, ptr @b$seg, !tbaa !2
  br label %5

5:
  %6 = phi i16 [ %math, %5 ], [ -320, %1 ]
  %7 = load i16, ptr @b$seg, !tbaa !2
  %8 = inttoptr i16 %7 to ptr addrspace(2)
  %9 = addrspacecast ptr addrspace(2) %8 to ptr addrspace(1)
  %10 = getelementptr i8, ptr addrspace(1) %9, i16 %6
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 320
  store volatile i8 0, ptr addrspace(1) %11
  %12 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %6, i16 1)
  %math = extractvalue { i16, i1 } %12, 0
  %ov = extractvalue { i16, i1 } %12, 1
  br i1 %ov, label %13, label %5

13:
  %14 = add nuw nsw i16 %2, 1
  %exitcond1 = icmp eq i16 %14, 200
  br i1 %exitcond1, label %15, label %1

15:
  store i16 -24576, ptr @b$seg, !tbaa !2
  %16 = load i16, ptr %0
  switch i16 %16, label %b2 [
    i16 1, label %17
    i16 2, label %b20
    i16 3, label %b55
  ]

17:
  %18 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %19 = inttoptr i16 %18 to ptr addrspace(2), !llrm.descriptor !89
  %20 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %21 = inttoptr i16 %20 to ptr addrspace(2), !llrm.descriptor !89
  %22 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %23 = inttoptr i16 %22 to ptr addrspace(2), !llrm.descriptor !89
  br label %b8

b2:
  ret void

b8:
  %24 = phi i16 [ %98, %b8 ], [ 0, %17 ]
  %25 = addrspacecast ptr addrspace(2) %23 to ptr addrspace(1)
  %26 = addrspacecast ptr addrspace(2) %21 to ptr addrspace(1)
  %27 = addrspacecast ptr addrspace(2) %19 to ptr addrspace(1)
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %29 = add i16 %24, -5
  store i16 %29, ptr addrspace(1) %28, !tbaa !20
  %30 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  store i16 5, ptr addrspace(1) %30, !tbaa !24
  %31 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  store i16 5, ptr addrspace(1) %31, !tbaa !22
  %32 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %33 = getelementptr i8, ptr addrspace(1) %32, i16 10
  store i16 %29, ptr addrspace(1) %33, !tbaa !20
  %34 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %35 = getelementptr i8, ptr addrspace(1) %34, i16 10
  store i16 5, ptr addrspace(1) %35, !tbaa !24
  %36 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %37 = getelementptr i8, ptr addrspace(1) %36, i16 10
  store i16 -5, ptr addrspace(1) %37, !tbaa !22
  %38 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 20
  store i16 %29, ptr addrspace(1) %39, !tbaa !20
  %40 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %41 = getelementptr i8, ptr addrspace(1) %40, i16 20
  store i16 -5, ptr addrspace(1) %41, !tbaa !24
  %42 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %43 = getelementptr i8, ptr addrspace(1) %42, i16 20
  store i16 5, ptr addrspace(1) %43, !tbaa !22
  %44 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %45 = getelementptr i8, ptr addrspace(1) %44, i16 30
  store i16 %29, ptr addrspace(1) %45, !tbaa !20
  %46 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %47 = getelementptr i8, ptr addrspace(1) %46, i16 30
  store i16 -5, ptr addrspace(1) %47, !tbaa !24
  %48 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %49 = getelementptr i8, ptr addrspace(1) %48, i16 30
  store i16 -5, ptr addrspace(1) %49, !tbaa !22
  %50 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %51 = getelementptr i8, ptr addrspace(1) %50, i16 40
  store i16 -5, ptr addrspace(1) %51, !tbaa !20
  %52 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %53 = getelementptr i8, ptr addrspace(1) %52, i16 40
  store i16 5, ptr addrspace(1) %53, !tbaa !24
  %54 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %55 = getelementptr i8, ptr addrspace(1) %54, i16 40
  store i16 %29, ptr addrspace(1) %55, !tbaa !22
  %56 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %57 = getelementptr i8, ptr addrspace(1) %56, i16 50
  store i16 5, ptr addrspace(1) %57, !tbaa !20
  %58 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %59 = getelementptr i8, ptr addrspace(1) %58, i16 50
  store i16 5, ptr addrspace(1) %59, !tbaa !24
  %60 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %61 = getelementptr i8, ptr addrspace(1) %60, i16 50
  store i16 %29, ptr addrspace(1) %61, !tbaa !22
  %62 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %63 = getelementptr i8, ptr addrspace(1) %62, i16 60
  store i16 -5, ptr addrspace(1) %63, !tbaa !20
  %64 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %65 = getelementptr i8, ptr addrspace(1) %64, i16 60
  store i16 -5, ptr addrspace(1) %65, !tbaa !24
  %66 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %67 = getelementptr i8, ptr addrspace(1) %66, i16 60
  store i16 %29, ptr addrspace(1) %67, !tbaa !22
  %68 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %69 = getelementptr i8, ptr addrspace(1) %68, i16 70
  store i16 5, ptr addrspace(1) %69, !tbaa !20
  %70 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %71 = getelementptr i8, ptr addrspace(1) %70, i16 70
  store i16 -5, ptr addrspace(1) %71, !tbaa !24
  %72 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %73 = getelementptr i8, ptr addrspace(1) %72, i16 70
  store i16 %29, ptr addrspace(1) %73, !tbaa !22
  %74 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %75 = getelementptr i8, ptr addrspace(1) %74, i16 80
  store i16 5, ptr addrspace(1) %75, !tbaa !20
  %76 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %77 = getelementptr i8, ptr addrspace(1) %76, i16 80
  store i16 %29, ptr addrspace(1) %77, !tbaa !24
  %78 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %79 = getelementptr i8, ptr addrspace(1) %78, i16 80
  store i16 5, ptr addrspace(1) %79, !tbaa !22
  %80 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %81 = getelementptr i8, ptr addrspace(1) %80, i16 90
  store i16 5, ptr addrspace(1) %81, !tbaa !20
  %82 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %83 = getelementptr i8, ptr addrspace(1) %82, i16 90
  store i16 %29, ptr addrspace(1) %83, !tbaa !24
  %84 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %85 = getelementptr i8, ptr addrspace(1) %84, i16 90
  store i16 -5, ptr addrspace(1) %85, !tbaa !22
  %86 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %87 = getelementptr i8, ptr addrspace(1) %86, i16 100
  store i16 -5, ptr addrspace(1) %87, !tbaa !20
  %88 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %89 = getelementptr i8, ptr addrspace(1) %88, i16 100
  store i16 %29, ptr addrspace(1) %89, !tbaa !24
  %90 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %91 = getelementptr i8, ptr addrspace(1) %90, i16 100
  store i16 5, ptr addrspace(1) %91, !tbaa !22
  %92 = getelementptr i8, ptr addrspace(1) %27, i16 %24
  %93 = getelementptr i8, ptr addrspace(1) %92, i16 110
  store i16 -5, ptr addrspace(1) %93, !tbaa !20
  %94 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %95 = getelementptr i8, ptr addrspace(1) %94, i16 110
  store i16 %29, ptr addrspace(1) %95, !tbaa !24
  %96 = getelementptr i8, ptr addrspace(1) %25, i16 %24
  %97 = getelementptr i8, ptr addrspace(1) %96, i16 110
  store i16 -5, ptr addrspace(1) %97, !tbaa !22
  %98 = add nuw nsw i16 %24, 2
  %exitcond11 = icmp eq i16 %98, 10
  br i1 %exitcond11, label %b9, label %b8

b9:
  %99 = addrspacecast ptr addrspace(2) %23 to ptr addrspace(1)
  %100 = addrspacecast ptr addrspace(2) %21 to ptr addrspace(1)
  %101 = addrspacecast ptr addrspace(2) %19 to ptr addrspace(1)
  %102 = getelementptr i8, ptr addrspace(1) %101, i16 120
  store i16 5, ptr addrspace(1) %102, !tbaa !20
  %103 = getelementptr i8, ptr addrspace(1) %100, i16 120
  store i16 5, ptr addrspace(1) %103, !tbaa !24
  %104 = getelementptr i8, ptr addrspace(1) %99, i16 120
  store i16 5, ptr addrspace(1) %104, !tbaa !22
  %105 = getelementptr i8, ptr addrspace(1) %101, i16 122
  store i16 5, ptr addrspace(1) %105, !tbaa !20
  %106 = getelementptr i8, ptr addrspace(1) %100, i16 122
  store i16 5, ptr addrspace(1) %106, !tbaa !24
  %107 = getelementptr i8, ptr addrspace(1) %99, i16 122
  store i16 5, ptr addrspace(1) %107, !tbaa !22
  %108 = getelementptr i8, ptr addrspace(1) %101, i16 124
  store i16 5, ptr addrspace(1) %108, !tbaa !20
  %109 = getelementptr i8, ptr addrspace(1) %100, i16 124
  store i16 5, ptr addrspace(1) %109, !tbaa !24
  %110 = getelementptr i8, ptr addrspace(1) %99, i16 124
  store i16 5, ptr addrspace(1) %110, !tbaa !22
  %111 = getelementptr i8, ptr addrspace(1) %101, i16 126
  store i16 5, ptr addrspace(1) %111, !tbaa !20
  %112 = getelementptr i8, ptr addrspace(1) %100, i16 126
  store i16 5, ptr addrspace(1) %112, !tbaa !24
  %113 = getelementptr i8, ptr addrspace(1) %99, i16 126
  store i16 5, ptr addrspace(1) %113, !tbaa !22
  br label %b13

b13:
  %114 = phi i16 [ %173, %b19 ], [ 128, %b9 ]
  %115 = phi i16 [ 1, %b9 ], [ %172, %b19 ]
  %116 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %117 = load float, ptr %116
  %118 = fmul float %117, 6.400000e+01
  %119 = fadd float %118, -3.200000e+01
  %120 = tail call float @llvm.rint.f32(float %119)
  %121 = fcmp olt float %119, %120
  %122 = sitofp i1 %121 to float
  %123 = fadd float %120, %122
  %124 = tail call i16 @llvm.lrint.i16.f32(float %123)
  %125 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %126 = load float, ptr %125
  %127 = fmul float %126, 6.400000e+01
  %128 = fadd float %127, -3.200000e+01
  %129 = tail call float @llvm.rint.f32(float %128)
  %130 = fcmp olt float %128, %129
  %131 = sitofp i1 %130 to float
  %132 = fadd float %129, %131
  %133 = tail call i16 @llvm.lrint.i16.f32(float %132)
  %134 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %135 = load float, ptr %134
  %136 = fmul float %135, 6.400000e+01
  %137 = fadd float %136, -3.200000e+01
  %138 = tail call float @llvm.rint.f32(float %137)
  %139 = fcmp olt float %137, %138
  %140 = sitofp i1 %139 to float
  %141 = fadd float %138, %140
  %142 = tail call i16 @llvm.lrint.i16.f32(float %141)
  %143 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %144 = inttoptr i16 %143 to ptr addrspace(2), !llrm.descriptor !89
  %145 = addrspacecast ptr addrspace(2) %144 to ptr addrspace(1)
  %146 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %147 = inttoptr i16 %146 to ptr addrspace(2), !llrm.descriptor !89
  %148 = addrspacecast ptr addrspace(2) %147 to ptr addrspace(1)
  %149 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %150 = inttoptr i16 %149 to ptr addrspace(2), !llrm.descriptor !89
  %151 = addrspacecast ptr addrspace(2) %150 to ptr addrspace(1)
  %152 = getelementptr i8, ptr addrspace(1) %151, i16 %114
  %153 = getelementptr i8, ptr addrspace(1) %148, i16 %114
  %154 = getelementptr i8, ptr addrspace(1) %145, i16 %114
  br label %b18

b18:
  %155 = phi i16 [ %171, %b18 ], [ 0, %b13 ]
  %156 = addrspacecast ptr addrspace(2) %150 to ptr addrspace(1)
  %157 = addrspacecast ptr addrspace(2) %147 to ptr addrspace(1)
  %158 = addrspacecast ptr addrspace(2) %144 to ptr addrspace(1)
  %159 = getelementptr i8, ptr addrspace(1) %154, i16 %155
  %160 = getelementptr i8, ptr addrspace(1) %158, i16 %155
  %161 = load i16, ptr addrspace(1) %160, !tbaa !20
  %162 = add i16 %161, %124
  store i16 %162, ptr addrspace(1) %159, !tbaa !20
  %163 = getelementptr i8, ptr addrspace(1) %153, i16 %155
  %164 = getelementptr i8, ptr addrspace(1) %157, i16 %155
  %165 = load i16, ptr addrspace(1) %164, !tbaa !24
  %166 = add i16 %165, %133
  store i16 %166, ptr addrspace(1) %163, !tbaa !24
  %167 = getelementptr i8, ptr addrspace(1) %152, i16 %155
  %168 = getelementptr i8, ptr addrspace(1) %156, i16 %155
  %169 = load i16, ptr addrspace(1) %168, !tbaa !22
  %170 = add i16 %169, %142
  store i16 %170, ptr addrspace(1) %167, !tbaa !22
  %171 = add nuw nsw i16 %155, 2
  %exitcond12 = icmp eq i16 %171, 128
  br i1 %exitcond12, label %b19, label %b18

b19:
  %172 = add nuw nsw i16 %115, 1
  %173 = add nuw nsw i16 %114, 128
  %exitcond13 = icmp eq i16 %172, 64
  br i1 %exitcond13, label %b2, label %b13

b20:
  %174 = tail call i16 @llvm.lrint.i16.f32(float 1.125000e+01)
  %175 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %176 = inttoptr i16 %175 to ptr addrspace(2), !llrm.descriptor !89
  %177 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %178 = inttoptr i16 %177 to ptr addrspace(2), !llrm.descriptor !89
  %179 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %180 = inttoptr i16 %179 to ptr addrspace(2), !llrm.descriptor !89
  br label %b22

b22:
  %181 = phi i16 [ %211, %b28 ], [ 0, %b20 ]
  %182 = phi i16 [ 90, %b20 ], [ %210, %b28 ]
  %183 = icmp sgt i16 %174, -1
  br i1 %183, label %b23, label %b24

b23:
  %184 = icmp slt i16 %182, 271
  br i1 %184, label %b25, label %186

b24:
  %185 = icmp sgt i16 %182, 269
  br i1 %185, label %b25, label %186

186:
  %187 = addrspacecast ptr addrspace(2) %180 to ptr addrspace(1)
  %188 = addrspacecast ptr addrspace(2) %178 to ptr addrspace(1)
  %189 = addrspacecast ptr addrspace(2) %176 to ptr addrspace(1)
  %190 = getelementptr i8, ptr addrspace(1) %188, i16 32
  %191 = getelementptr i8, ptr addrspace(1) %187, i16 32
  %192 = getelementptr i8, ptr addrspace(1) %189, i16 32
  br label %b34

b25:
  %193 = sitofp i16 %182 to float
  %194 = fdiv float %193, 0x404CA5DC20000000
  %195 = fpround float %194 to float
  %196 = tail call float @llvm.fabs.f32(float %195)
  %197 = fcmp ogt float %196, 0x41E0000000000000
  br i1 %197, label %b27, label %b28, !prof !83

b27:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b28:
  %198 = addrspacecast ptr addrspace(2) %180 to ptr addrspace(1)
  %199 = addrspacecast ptr addrspace(2) %178 to ptr addrspace(1)
  %200 = addrspacecast ptr addrspace(2) %176 to ptr addrspace(1)
  %201 = getelementptr i8, ptr addrspace(1) %200, i16 %181
  %202 = tail call float @llvm.cos.f32(float %195)
  %203 = fmul float %202, 6.300000e+01
  %204 = tail call i16 @llvm.lrint.i16.f32(float %203)
  store i16 %204, ptr addrspace(1) %201, !tbaa !20
  %205 = getelementptr i8, ptr addrspace(1) %199, i16 %181
  %206 = tail call float @llvm.sin.f32(float %195)
  %207 = fmul float %206, 6.300000e+01
  %208 = tail call i16 @llvm.lrint.i16.f32(float %207)
  store i16 %208, ptr addrspace(1) %205, !tbaa !24
  %209 = getelementptr i8, ptr addrspace(1) %198, i16 %181
  store i16 0, ptr addrspace(1) %209, !tbaa !22
  %210 = add nsw i16 %182, %174
  %211 = add i16 %181, 2
  br label %b22

b34:
  %212 = phi ptr addrspace(1) [ %192, %186 ], [ %256, %b44 ]
  %213 = phi ptr addrspace(1) [ %191, %186 ], [ %255, %b44 ]
  %214 = phi ptr addrspace(1) [ %190, %186 ], [ %254, %b44 ]
  %215 = phi i16 [ %253, %b44 ], [ 1, %186 ]
  %216 = phi float [ %218, %b44 ], [ 0.000000e+00, %186 ]
  %217 = fadd float %216, 2.250000e+01
  %218 = fpround float %217 to float
  %219 = fdiv float %218, 0x404CA5DC20000000
  %220 = fpround float %219 to float
  %221 = tail call float @llvm.fabs.f32(float %220)
  %222 = fcmp ogt float %221, 0x41E0000000000000
  br i1 %222, label %b36, label %b37, !prof !83

b36:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b37:
  %223 = tail call float @llvm.cos.f32(float %220)
  %224 = fpround float %223 to float
  %225 = tail call float @llvm.sin.f32(float %220)
  %226 = fpround float %225 to float
  br label %b43

b43:
  %227 = phi i16 [ %252, %b43 ], [ 0, %b37 ]
  %228 = addrspacecast ptr addrspace(2) %180 to ptr addrspace(1)
  %229 = addrspacecast ptr addrspace(2) %178 to ptr addrspace(1)
  %230 = addrspacecast ptr addrspace(2) %176 to ptr addrspace(1)
  %231 = getelementptr i8, ptr addrspace(1) %212, i16 %227
  %232 = getelementptr i8, ptr addrspace(1) %230, i16 %227
  %233 = load i16, ptr addrspace(1) %232, !tbaa !20
  %234 = sitofp i16 %233 to float
  %235 = fmul float %224, %234
  %236 = getelementptr i8, ptr addrspace(1) %228, i16 %227
  %237 = load i16, ptr addrspace(1) %236, !tbaa !22
  %238 = sitofp i16 %237 to float
  %239 = fmul float %226, %238
  %240 = fsub float %235, %239
  %241 = tail call i16 @llvm.lrint.i16.f32(float %240)
  store i16 %241, ptr addrspace(1) %231, !tbaa !20
  %242 = getelementptr i8, ptr addrspace(1) %213, i16 %227
  %243 = load i16, ptr addrspace(1) %232, !tbaa !20
  %244 = sitofp i16 %243 to float
  %245 = fmul float %226, %244
  %246 = fmul float %224, %238
  %247 = fadd float %246, %245
  %248 = tail call i16 @llvm.lrint.i16.f32(float %247)
  store i16 %248, ptr addrspace(1) %242, !tbaa !22
  %249 = getelementptr i8, ptr addrspace(1) %214, i16 %227
  %250 = getelementptr i8, ptr addrspace(1) %229, i16 %227
  %251 = load i16, ptr addrspace(1) %250, !tbaa !24
  store i16 %251, ptr addrspace(1) %249, !tbaa !24
  %252 = add nuw nsw i16 %227, 2
  %exitcond7 = icmp eq i16 %252, 32
  br i1 %exitcond7, label %b44, label %b43

b44:
  %253 = add nuw nsw i16 %215, 1
  %254 = getelementptr i8, ptr addrspace(1) %214, i16 32
  %255 = getelementptr i8, ptr addrspace(1) %213, i16 32
  %256 = getelementptr i8, ptr addrspace(1) %212, i16 32
  %exitcond8 = icmp eq i16 %253, 16
  br i1 %exitcond8, label %257, label %b34

257:
  br label %b48

b48:
  %258 = phi i16 [ 512, %257 ], [ %317, %b54 ]
  %259 = phi i16 [ %316, %b54 ], [ 1, %257 ]
  %260 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %261 = load float, ptr %260
  %262 = fmul float %261, 5.120000e+02
  %263 = fadd float %262, -2.560000e+02
  %264 = tail call float @llvm.rint.f32(float %263)
  %265 = fcmp olt float %263, %264
  %266 = sitofp i1 %265 to float
  %267 = fadd float %264, %266
  %268 = tail call i16 @llvm.lrint.i16.f32(float %267)
  %269 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %270 = load float, ptr %269
  %271 = fmul float %270, 5.120000e+02
  %272 = fadd float %271, -2.560000e+02
  %273 = tail call float @llvm.rint.f32(float %272)
  %274 = fcmp olt float %272, %273
  %275 = sitofp i1 %274 to float
  %276 = fadd float %273, %275
  %277 = tail call i16 @llvm.lrint.i16.f32(float %276)
  %278 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %279 = load float, ptr %278
  %280 = fmul float %279, 5.120000e+02
  %281 = fadd float %280, -2.560000e+02
  %282 = tail call float @llvm.rint.f32(float %281)
  %283 = fcmp olt float %281, %282
  %284 = sitofp i1 %283 to float
  %285 = fadd float %282, %284
  %286 = tail call i16 @llvm.lrint.i16.f32(float %285)
  %287 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %288 = inttoptr i16 %287 to ptr addrspace(2), !llrm.descriptor !89
  %289 = addrspacecast ptr addrspace(2) %288 to ptr addrspace(1)
  %290 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %291 = inttoptr i16 %290 to ptr addrspace(2), !llrm.descriptor !89
  %292 = addrspacecast ptr addrspace(2) %291 to ptr addrspace(1)
  %293 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %294 = inttoptr i16 %293 to ptr addrspace(2), !llrm.descriptor !89
  %295 = addrspacecast ptr addrspace(2) %294 to ptr addrspace(1)
  %296 = getelementptr i8, ptr addrspace(1) %295, i16 %258
  %297 = getelementptr i8, ptr addrspace(1) %292, i16 %258
  %298 = getelementptr i8, ptr addrspace(1) %289, i16 %258
  br label %b53

b53:
  %299 = phi i16 [ %315, %b53 ], [ 0, %b48 ]
  %300 = addrspacecast ptr addrspace(2) %294 to ptr addrspace(1)
  %301 = addrspacecast ptr addrspace(2) %291 to ptr addrspace(1)
  %302 = addrspacecast ptr addrspace(2) %288 to ptr addrspace(1)
  %303 = getelementptr i8, ptr addrspace(1) %298, i16 %299
  %304 = getelementptr i8, ptr addrspace(1) %302, i16 %299
  %305 = load i16, ptr addrspace(1) %304, !tbaa !20
  %306 = add i16 %305, %268
  store i16 %306, ptr addrspace(1) %303, !tbaa !20
  %307 = getelementptr i8, ptr addrspace(1) %297, i16 %299
  %308 = getelementptr i8, ptr addrspace(1) %301, i16 %299
  %309 = load i16, ptr addrspace(1) %308, !tbaa !24
  %310 = add i16 %309, %277
  store i16 %310, ptr addrspace(1) %307, !tbaa !24
  %311 = getelementptr i8, ptr addrspace(1) %296, i16 %299
  %312 = getelementptr i8, ptr addrspace(1) %300, i16 %299
  %313 = load i16, ptr addrspace(1) %312, !tbaa !22
  %314 = add i16 %313, %286
  store i16 %314, ptr addrspace(1) %311, !tbaa !22
  %315 = add nuw nsw i16 %299, 2
  %exitcond9 = icmp eq i16 %315, 512
  br i1 %exitcond9, label %b54, label %b53

b54:
  %316 = add nuw nsw i16 %259, 1
  %317 = add nuw nsw i16 %258, 512
  %exitcond10 = icmp eq i16 %316, 16
  br i1 %exitcond10, label %b2, label %b48

b55:
  %318 = tail call i16 @llvm.lrint.i16.f32(float 2.250000e+01)
  %319 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %320 = inttoptr i16 %319 to ptr addrspace(2), !llrm.descriptor !89
  %321 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %322 = inttoptr i16 %321 to ptr addrspace(2), !llrm.descriptor !89
  %323 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %324 = inttoptr i16 %323 to ptr addrspace(2), !llrm.descriptor !89
  br label %b57

b57:
  %325 = phi i16 [ %352, %b63 ], [ 0, %b55 ]
  %326 = phi i16 [ 0, %b55 ], [ %351, %b63 ]
  %327 = icmp sgt i16 %318, -1
  br i1 %327, label %b58, label %b59

b58:
  %328 = icmp slt i16 %326, 360
  br i1 %328, label %b60, label %b61

b59:
  %329 = icmp sgt i16 %326, 358
  br i1 %329, label %b60, label %b61

b60:
  %330 = sitofp i16 %326 to float
  %331 = fdiv float %330, 0x404CA5DC20000000
  %332 = fpround float %331 to float
  %333 = tail call float @llvm.fabs.f32(float %332)
  %334 = fcmp ogt float %333, 0x41E0000000000000
  br i1 %334, label %b62, label %b63, !prof !83

b61:
  %335 = fdiv float 9.000000e+01, 0x404CA5DC20000000
  %336 = fpround float %335 to float
  %337 = tail call float @llvm.fabs.f32(float %336)
  %338 = fcmp ogt float %337, 0x41E0000000000000
  br i1 %338, label %b66, label %b67, !prof !83

b62:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b63:
  %339 = addrspacecast ptr addrspace(2) %324 to ptr addrspace(1)
  %340 = addrspacecast ptr addrspace(2) %322 to ptr addrspace(1)
  %341 = addrspacecast ptr addrspace(2) %320 to ptr addrspace(1)
  %342 = getelementptr i8, ptr addrspace(1) %341, i16 %325
  %343 = tail call float @llvm.cos.f32(float %332)
  %344 = fmul float %343, 6.400000e+01
  %345 = tail call i16 @llvm.lrint.i16.f32(float %344)
  store i16 %345, ptr addrspace(1) %342, !tbaa !20
  %346 = getelementptr i8, ptr addrspace(1) %340, i16 %325
  %347 = tail call float @llvm.sin.f32(float %332)
  %348 = fmul float %347, 6.400000e+01
  %349 = tail call i16 @llvm.lrint.i16.f32(float %348)
  store i16 %349, ptr addrspace(1) %346, !tbaa !24
  %350 = getelementptr i8, ptr addrspace(1) %339, i16 %325
  store i16 0, ptr addrspace(1) %350, !tbaa !22
  %351 = add nsw i16 %326, %318
  %352 = add i16 %325, 2
  br label %b57

b66:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b67:
  %353 = tail call float @llvm.cos.f32(float %336)
  %354 = fpround float %353 to float
  %355 = tail call float @llvm.sin.f32(float %336)
  %356 = fpround float %355 to float
  br label %b73

357:
  %358 = addrspacecast ptr addrspace(2) %324 to ptr addrspace(1)
  %359 = addrspacecast ptr addrspace(2) %322 to ptr addrspace(1)
  %360 = addrspacecast ptr addrspace(2) %320 to ptr addrspace(1)
  store float %371, ptr @"XP!", align 4, !tbaa !2
  %361 = getelementptr i8, ptr addrspace(1) %358, i16 32
  %362 = getelementptr i8, ptr addrspace(1) %359, i16 32
  %363 = getelementptr i8, ptr addrspace(1) %360, i16 32
  br label %b78

b73:
  %364 = phi i16 [ %388, %b73 ], [ -32, %b67 ]
  %365 = addrspacecast ptr addrspace(2) %324 to ptr addrspace(1)
  %366 = addrspacecast ptr addrspace(2) %322 to ptr addrspace(1)
  %367 = addrspacecast ptr addrspace(2) %320 to ptr addrspace(1)
  %368 = getelementptr i8, ptr addrspace(1) %367, i16 %364
  %369 = getelementptr i8, ptr addrspace(1) %368, i16 32
  %370 = load i16, ptr addrspace(1) %369, !tbaa !20
  %371 = sitofp i16 %370 to float
  %372 = fmul float %354, %371
  %373 = getelementptr i8, ptr addrspace(1) %365, i16 %364
  %374 = getelementptr i8, ptr addrspace(1) %373, i16 32
  %375 = load i16, ptr addrspace(1) %374, !tbaa !22
  %376 = sitofp i16 %375 to float
  %377 = fmul float %356, %376
  %378 = fsub float %372, %377
  %379 = tail call i16 @llvm.lrint.i16.f32(float %378)
  store i16 %379, ptr addrspace(1) %369, !tbaa !20
  %380 = fmul float %356, %371
  %381 = fmul float %354, %376
  %382 = fadd float %380, %381
  %383 = tail call i16 @llvm.lrint.i16.f32(float %382)
  store i16 %383, ptr addrspace(1) %374, !tbaa !22
  %384 = getelementptr i8, ptr addrspace(1) %366, i16 %364
  %385 = getelementptr i8, ptr addrspace(1) %384, i16 32
  %386 = load i16, ptr addrspace(1) %385, !tbaa !24
  %387 = add i16 %386, -192
  store i16 %387, ptr addrspace(1) %385, !tbaa !24
  %388 = add nsw i16 %364, 2
  %exitcond2 = icmp eq i16 %388, 0
  br i1 %exitcond2, label %357, label %b73

b78:
  %389 = phi ptr addrspace(1) [ %433, %b88 ], [ %363, %357 ]
  %390 = phi ptr addrspace(1) [ %432, %b88 ], [ %362, %357 ]
  %391 = phi ptr addrspace(1) [ %431, %b88 ], [ %361, %357 ]
  %392 = phi float [ 0.000000e+00, %357 ], [ %395, %b88 ]
  %393 = phi i16 [ 1, %357 ], [ %430, %b88 ]
  %394 = fadd float %392, 1.125000e+01
  %395 = fpround float %394 to float
  %396 = fdiv float %395, 0x404CA5DC20000000
  %397 = fpround float %396 to float
  %398 = tail call float @llvm.fabs.f32(float %397)
  %399 = fcmp ogt float %398, 0x41E0000000000000
  br i1 %399, label %b80, label %b81, !prof !83

b80:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b81:
  %400 = tail call float @llvm.cos.f32(float %397)
  %401 = fpround float %400 to float
  %402 = tail call float @llvm.sin.f32(float %397)
  %403 = fpround float %402 to float
  br label %b87

b87:
  %404 = phi i16 [ %429, %b87 ], [ 0, %b81 ]
  %405 = addrspacecast ptr addrspace(2) %324 to ptr addrspace(1)
  %406 = addrspacecast ptr addrspace(2) %322 to ptr addrspace(1)
  %407 = addrspacecast ptr addrspace(2) %320 to ptr addrspace(1)
  %408 = getelementptr i8, ptr addrspace(1) %389, i16 %404
  %409 = getelementptr i8, ptr addrspace(1) %407, i16 %404
  %410 = load i16, ptr addrspace(1) %409, !tbaa !20
  %411 = sitofp i16 %410 to float
  %412 = fmul float %401, %411
  %413 = getelementptr i8, ptr addrspace(1) %406, i16 %404
  %414 = load i16, ptr addrspace(1) %413, !tbaa !24
  %415 = sitofp i16 %414 to float
  %416 = fmul float %403, %415
  %417 = fsub float %412, %416
  %418 = tail call i16 @llvm.lrint.i16.f32(float %417)
  store i16 %418, ptr addrspace(1) %408, !tbaa !20
  %419 = getelementptr i8, ptr addrspace(1) %390, i16 %404
  %420 = load i16, ptr addrspace(1) %409, !tbaa !20
  %421 = sitofp i16 %420 to float
  %422 = fmul float %403, %421
  %423 = fmul float %401, %415
  %424 = fadd float %423, %422
  %425 = tail call i16 @llvm.lrint.i16.f32(float %424)
  store i16 %425, ptr addrspace(1) %419, !tbaa !24
  %426 = getelementptr i8, ptr addrspace(1) %391, i16 %404
  %427 = getelementptr i8, ptr addrspace(1) %405, i16 %404
  %428 = load i16, ptr addrspace(1) %427, !tbaa !22
  store i16 %428, ptr addrspace(1) %426, !tbaa !22
  %429 = add nuw nsw i16 %404, 2
  %exitcond3 = icmp eq i16 %429, 32
  br i1 %exitcond3, label %b88, label %b87

b88:
  %430 = add nuw nsw i16 %393, 1
  %431 = getelementptr i8, ptr addrspace(1) %391, i16 32
  %432 = getelementptr i8, ptr addrspace(1) %390, i16 32
  %433 = getelementptr i8, ptr addrspace(1) %389, i16 32
  %exitcond4 = icmp eq i16 %430, 32
  br i1 %exitcond4, label %434, label %b78

434:
  br label %b92

b92:
  %435 = phi i16 [ 1024, %434 ], [ %590, %b110 ]
  %436 = phi i16 [ %589, %b110 ], [ 1, %434 ]
  %437 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %438 = load float, ptr %437
  %439 = fmul float %438, 1.800000e+02
  %440 = tail call float @llvm.rint.f32(float %439)
  %441 = fcmp olt float %439, %440
  %442 = sitofp i1 %441 to float
  %443 = fadd float %440, %442
  %444 = fadd float %443, -9.000000e+01
  %445 = fdiv float %444, 0x404CA5DC20000000
  %446 = fpround float %445 to float
  %447 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %448 = load float, ptr %447
  %449 = fmul float %448, 1.800000e+02
  %450 = tail call float @llvm.rint.f32(float %449)
  %451 = fcmp olt float %449, %450
  %452 = sitofp i1 %451 to float
  %453 = fadd float %450, %452
  %454 = fadd float %453, -9.000000e+01
  %455 = fdiv float %454, 0x404CA5DC20000000
  %456 = fpround float %455 to float
  %457 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %458 = load float, ptr %457
  %459 = fmul float %458, 1.800000e+02
  %460 = tail call float @llvm.rint.f32(float %459)
  %461 = fcmp olt float %459, %460
  %462 = sitofp i1 %461 to float
  %463 = fadd float %460, %462
  %464 = fadd float %463, -9.000000e+01
  %465 = fdiv float %464, 0x404CA5DC20000000
  %466 = fpround float %465 to float
  %467 = tail call float @llvm.fabs.f32(float %446)
  %468 = fcmp ogt float %467, 0x41E0000000000000
  br i1 %468, label %b94, label %b95, !prof !83

b94:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b95:
  %469 = tail call float @llvm.cos.f32(float %446)
  %470 = fpround float %469 to float
  %471 = tail call float @llvm.fabs.f32(float %456)
  %472 = fcmp ogt float %471, 0x41E0000000000000
  br i1 %472, label %b96, label %b97, !prof !83

b96:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b97:
  %473 = tail call float @llvm.cos.f32(float %456)
  %474 = fpround float %473 to float
  %475 = tail call float @llvm.fabs.f32(float %466)
  %476 = fcmp ogt float %475, 0x41E0000000000000
  br i1 %476, label %b98, label %b99, !prof !83

b98:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b99:
  %477 = tail call float @llvm.cos.f32(float %466)
  %478 = fpround float %477 to float
  %479 = tail call float @llvm.sin.f32(float %446)
  %480 = fpround float %479 to float
  %481 = tail call float @llvm.sin.f32(float %456)
  %482 = fpround float %481 to float
  %483 = tail call float @llvm.sin.f32(float %466)
  %484 = fpround float %483 to float
  %485 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %486 = load float, ptr %485
  %487 = fmul float %486, 1.024000e+03
  %488 = fadd float %487, -5.120000e+02
  %489 = tail call float @llvm.rint.f32(float %488)
  %490 = fcmp olt float %488, %489
  %491 = sitofp i1 %490 to float
  %492 = fadd float %489, %491
  %493 = tail call i16 @llvm.lrint.i16.f32(float %492)
  %494 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %495 = load float, ptr %494
  %496 = fmul float %495, 1.024000e+03
  %497 = fadd float %496, -5.120000e+02
  %498 = tail call float @llvm.rint.f32(float %497)
  %499 = fcmp olt float %497, %498
  %500 = sitofp i1 %499 to float
  %501 = fadd float %498, %500
  %502 = tail call i16 @llvm.lrint.i16.f32(float %501)
  %503 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %504 = load float, ptr %503
  %505 = fmul float %504, 1.024000e+03
  %506 = fadd float %505, -5.120000e+02
  %507 = tail call float @llvm.rint.f32(float %506)
  %508 = fcmp olt float %506, %507
  %509 = sitofp i1 %508 to float
  %510 = fadd float %507, %509
  %511 = tail call i16 @llvm.lrint.i16.f32(float %510)
  %512 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"X!", i16 2), !tbaa !2
  %513 = inttoptr i16 %512 to ptr addrspace(2), !llrm.descriptor !89
  %514 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %515 = inttoptr i16 %514 to ptr addrspace(2), !llrm.descriptor !89
  %516 = addrspacecast ptr addrspace(2) %515 to ptr addrspace(1)
  %517 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %518 = inttoptr i16 %517 to ptr addrspace(2), !llrm.descriptor !89
  %519 = addrspacecast ptr addrspace(2) %518 to ptr addrspace(1)
  %520 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Z!", i16 2), !tbaa !2
  %521 = inttoptr i16 %520 to ptr addrspace(2), !llrm.descriptor !89
  %522 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Y!", i16 2), !tbaa !2
  %523 = inttoptr i16 %522 to ptr addrspace(2), !llrm.descriptor !89
  %524 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %525 = inttoptr i16 %524 to ptr addrspace(2), !llrm.descriptor !89
  %526 = addrspacecast ptr addrspace(2) %525 to ptr addrspace(1)
  %527 = sitofp i16 %493 to float
  %528 = sitofp i16 %502 to float
  %529 = sitofp i16 %511 to float
  %530 = getelementptr i8, ptr addrspace(1) %519, i16 %435
  %531 = getelementptr i8, ptr addrspace(1) %526, i16 %435
  %532 = getelementptr i8, ptr addrspace(1) %516, i16 %435
  br label %b109

b109:
  %533 = phi i16 [ %588, %b109 ], [ 0, %b99 ]
  %534 = addrspacecast ptr addrspace(2) %525 to ptr addrspace(1)
  %535 = addrspacecast ptr addrspace(2) %523 to ptr addrspace(1)
  %536 = addrspacecast ptr addrspace(2) %521 to ptr addrspace(1)
  %537 = addrspacecast ptr addrspace(2) %518 to ptr addrspace(1)
  %538 = addrspacecast ptr addrspace(2) %515 to ptr addrspace(1)
  %539 = addrspacecast ptr addrspace(2) %513 to ptr addrspace(1)
  %540 = shl nuw nsw i16 %533, 1
  %541 = getelementptr i8, ptr addrspace(1) %539, i16 %540
  %542 = getelementptr i8, ptr addrspace(1) %538, i16 %533
  %543 = load i16, ptr addrspace(1) %542, !tbaa !20
  %544 = sitofp i16 %543 to float
  %545 = fmul float %474, %544
  %546 = getelementptr i8, ptr addrspace(1) %537, i16 %533
  %547 = load i16, ptr addrspace(1) %546, !tbaa !22
  %548 = sitofp i16 %547 to float
  %549 = fmul float %482, %548
  %550 = fsub float %545, %549
  %551 = fpround float %550 to float
  %552 = shl nuw nsw i16 %533, 1
  %553 = getelementptr i8, ptr addrspace(1) %536, i16 %552
  %554 = fmul float %482, %544
  %555 = fmul float %474, %548
  %556 = fadd float %554, %555
  %557 = fpround float %556 to float
  %558 = shl nuw nsw i16 %533, 1
  %559 = getelementptr i8, ptr addrspace(1) %535, i16 %558
  %560 = getelementptr i8, ptr addrspace(1) %534, i16 %533
  %561 = load i16, ptr addrspace(1) %560, !tbaa !24
  %562 = sitofp i16 %561 to float
  %563 = fmul float %470, %562
  %564 = fmul float %480, %557
  %565 = fsub float %563, %564
  %566 = fpround float %565 to float
  %567 = fmul float %480, %562
  %568 = fmul float %470, %557
  %569 = fadd float %568, %567
  %570 = fpround float %569 to float
  store float %570, ptr addrspace(1) %553, !tbaa !60
  %571 = fmul float %478, %551
  %572 = fmul float %484, %566
  %573 = fsub float %571, %572
  %574 = fpround float %573 to float
  store float %574, ptr addrspace(1) %541, !tbaa !58
  %575 = fmul float %484, %551
  %576 = fmul float %478, %566
  %577 = fadd float %575, %576
  %578 = fpround float %577 to float
  store float %578, ptr addrspace(1) %559, !tbaa !62
  %579 = getelementptr i8, ptr addrspace(1) %532, i16 %533
  %580 = fadd float %527, %574
  %581 = tail call i16 @llvm.lrint.i16.f32(float %580)
  store i16 %581, ptr addrspace(1) %579, !tbaa !20
  %582 = getelementptr i8, ptr addrspace(1) %531, i16 %533
  %583 = fadd float %528, %578
  %584 = tail call i16 @llvm.lrint.i16.f32(float %583)
  store i16 %584, ptr addrspace(1) %582, !tbaa !24
  %585 = getelementptr i8, ptr addrspace(1) %530, i16 %533
  %586 = fadd float %529, %570
  %587 = tail call i16 @llvm.lrint.i16.f32(float %586)
  store i16 %587, ptr addrspace(1) %585, !tbaa !22
  %588 = add nuw nsw i16 %533, 2
  %exitcond5 = icmp eq i16 %588, 1024
  br i1 %exitcond5, label %b110, label %b109

b110:
  %589 = add nuw nsw i16 %436, 1
  %590 = add nuw nsw i16 %435, 1024
  %exitcond6 = icmp eq i16 %589, 8
  br i1 %exitcond6, label %b2, label %b92
}

define cc 1000 void @CROSFADE(ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %0, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %1, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %2, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %3, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %4, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %5) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree norecurse llrm-end-biased {
b1:
  %6 = load i16, ptr @"XIT%", !tbaa !2
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 2
  %8 = load i16, ptr %7, !tbaa !2
  %9 = getelementptr inbounds nuw i8, ptr %0, i16 10
  %10 = load i16, ptr %9, !tbaa !2
  %11 = inttoptr i16 %8 to ptr addrspace(2), !llrm.descriptor !90
  %12 = addrspacecast ptr addrspace(2) %11 to ptr addrspace(1)
  %13 = getelementptr i8, ptr addrspace(1) %12, i16 %10
  %14 = getelementptr inbounds nuw i8, ptr %1, i16 2
  %15 = load i16, ptr %14, !tbaa !2
  %16 = getelementptr inbounds nuw i8, ptr %1, i16 10
  %17 = load i16, ptr %16, !tbaa !2
  %18 = inttoptr i16 %15 to ptr addrspace(2), !llrm.descriptor !90
  %19 = addrspacecast ptr addrspace(2) %18 to ptr addrspace(1)
  %20 = getelementptr i8, ptr addrspace(1) %19, i16 %17
  %21 = getelementptr inbounds nuw i8, ptr %2, i16 2
  %22 = load i16, ptr %21, !tbaa !2
  %23 = getelementptr inbounds nuw i8, ptr %2, i16 10
  %24 = load i16, ptr %23, !tbaa !2
  %25 = inttoptr i16 %22 to ptr addrspace(2), !llrm.descriptor !90
  %26 = addrspacecast ptr addrspace(2) %25 to ptr addrspace(1)
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %24
  %28 = getelementptr inbounds nuw i8, ptr %3, i16 2
  %29 = load i16, ptr %28, !tbaa !2
  %30 = getelementptr inbounds nuw i8, ptr %3, i16 10
  %31 = load i16, ptr %30, !tbaa !2
  %32 = inttoptr i16 %29 to ptr addrspace(2), !llrm.descriptor !90
  %33 = addrspacecast ptr addrspace(2) %32 to ptr addrspace(1)
  %34 = getelementptr i8, ptr addrspace(1) %33, i16 %31
  %35 = getelementptr inbounds nuw i8, ptr %4, i16 2
  %36 = load i16, ptr %35, !tbaa !2
  %37 = getelementptr inbounds nuw i8, ptr %4, i16 10
  %38 = load i16, ptr %37, !tbaa !2
  %39 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !90
  %40 = addrspacecast ptr addrspace(2) %39 to ptr addrspace(1)
  %41 = getelementptr i8, ptr addrspace(1) %40, i16 %38
  %42 = getelementptr inbounds nuw i8, ptr %5, i16 2
  %43 = load i16, ptr %42, !tbaa !2
  %44 = getelementptr inbounds nuw i8, ptr %5, i16 10
  %45 = load i16, ptr %44, !tbaa !2
  %46 = inttoptr i16 %43 to ptr addrspace(2), !llrm.descriptor !90
  %47 = addrspacecast ptr addrspace(2) %46 to ptr addrspace(1)
  %48 = getelementptr i8, ptr addrspace(1) %47, i16 %45
  br label %b6

b2:
  ret void

b6:
  %49 = phi i16 [ 0, %b1 ], [ %58, %b19 ]
  switch i16 %6, label %b13 [
    i16 0, label %b8
    i16 1, label %b2
  ]

b8:
  %50 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %51 = icmp eq i8 %50, 1
  br i1 %51, label %b10.thread, label %b13

b10.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b13:
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  br label %b18

b18:
  %52 = phi i16 [ %84, %b34 ], [ 0, %b13 ]
  %53 = getelementptr i8, ptr addrspace(1) %13, i16 %52
  %54 = load i16, ptr addrspace(1) %53, !tbaa !4
  %55 = getelementptr i8, ptr addrspace(1) %20, i16 %52
  %56 = load i16, ptr addrspace(1) %55, !tbaa !4
  %57 = icmp slt i16 %54, %56
  br i1 %57, label %60, label %b21

b19:
  %58 = add nuw nsw i16 %49, 1
  %exitcond1 = icmp eq i16 %58, 64
  br i1 %exitcond1, label %b2, label %b6

b21:
  %59 = icmp sgt i16 %54, %56
  br i1 %59, label %60, label %b22

60:
  %sink1 = phi i16 [ -1, %b21 ], [ 1, %b18 ]
  %61 = add nsw i16 %54, %sink1
  store i16 %61, ptr addrspace(1) %53, !tbaa !4
  br label %b22

b22:
  %62 = getelementptr i8, ptr addrspace(1) %27, i16 %52
  %63 = load i16, ptr addrspace(1) %62, !tbaa !4
  %64 = getelementptr i8, ptr addrspace(1) %34, i16 %52
  %65 = load i16, ptr addrspace(1) %64, !tbaa !4
  %66 = icmp slt i16 %63, %65
  br i1 %66, label %68, label %b27

b27:
  %67 = icmp sgt i16 %63, %65
  br i1 %67, label %68, label %b28

68:
  %sink3 = phi i16 [ -1, %b27 ], [ 1, %b22 ]
  %69 = add nsw i16 %63, %sink3
  store i16 %69, ptr addrspace(1) %62, !tbaa !4
  br label %b28

b28:
  %70 = getelementptr i8, ptr addrspace(1) %41, i16 %52
  %71 = load i16, ptr addrspace(1) %70, !tbaa !4
  %72 = getelementptr i8, ptr addrspace(1) %48, i16 %52
  %73 = load i16, ptr addrspace(1) %72, !tbaa !4
  %74 = icmp slt i16 %71, %73
  br i1 %74, label %76, label %b33

b33:
  %75 = icmp sgt i16 %71, %73
  br i1 %75, label %76, label %b34

76:
  %sink5 = phi i16 [ -1, %b33 ], [ 1, %b28 ]
  %77 = add nsw i16 %71, %sink5
  store i16 %77, ptr addrspace(1) %70, !tbaa !4
  br label %b34

b34:
  %78 = phi i16 [ %71, %b33 ], [ %77, %76 ]
  %79 = load i16, ptr addrspace(1) %53, !tbaa !4
  %80 = trunc i16 %79 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %80) memory(inaccessiblemem: readwrite)
  %81 = load i16, ptr addrspace(1) %62, !tbaa !4
  %82 = trunc i16 %81 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %82) memory(inaccessiblemem: readwrite)
  %83 = trunc i16 %78 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %83) memory(inaccessiblemem: readwrite)
  %84 = add nuw nsw i16 %52, 2
  %exitcond = icmp eq i16 %84, 512
  br i1 %exitcond, label %b19, label %b18
}

define cc 1000 void @CYCLEBLOBS() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  br label %b6

b2:
  ret void

0:
  %1 = tail call i32 @llvm.lrint.i32.f32(float 1.500000e+00)
  %2 = sitofp i32 %1 to float
  br label %5

b6:
  %3 = phi i16 [ 0, %b1 ], [ %4, %b6 ]
  %tmp1 = trunc i16 %3 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp1) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %4 = add nuw nsw i16 %3, 1
  %exitcond = icmp eq i16 %4, 128
  br i1 %exitcond, label %0, label %b6

5:
  %6 = phi i16 [ 0, %0 ], [ %45, %b17 ]
  %7 = phi i16 [ 0, %0 ], [ %19, %b17 ]
  %8 = sub nuw nsw i16 100, %7
  %9 = mul nuw nsw i16 %8, %8
  br label %b16

b16:
  %10 = phi i16 [ %6, %5 ], [ %45, %b34 ]
  %11 = phi i16 [ 0, %5 ], [ %46, %b34 ]
  %12 = sub nuw nsw i16 160, %11
  %13 = mul nuw nsw i16 %12, %12
  %14 = add nuw i16 %9, %13
  %15 = uitofp i16 %14 to float
  %16 = tail call float @llvm.sqrt.f32(float %15)
  %17 = fpround float %16 to float
  %18 = fcmp ogt float %17, 0.000000e+00
  br i1 %18, label %b18, label %b19

b17:
  %19 = add nuw nsw i16 %7, 1
  %exitcond2 = icmp eq i16 %19, 100
  br i1 %exitcond2, label %20, label %5

20:
  br label %b41

b18:
  %21 = tail call float @llvm.log2.f32(float %17)
  %22 = fmul float %21, 1.500000e+00
  %23 = fcmp ult float %22, 3.276750e+04
  br i1 %23, label %b28, label %b27, !prof !108

b19:
  %24 = fcmp oeq float %17, 0.000000e+00
  br i1 %24, label %b26, label %b22

b22:
  %25 = fcmp oeq float %2, 1.500000e+00
  br i1 %25, label %b23, label %b25, !prof !84

b23:
  %26 = fneg float %17
  %27 = tail call float @llvm.log2.f32(float %26)
  %28 = fmul float %27, 1.500000e+00
  %29 = fcmp ult float %28, 3.276750e+04
  br i1 %29, label %b32, label %b31, !prof !107

b25:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b26:
  %30 = phi float [ %34, %b28 ], [ %40, %b32 ], [ 0.000000e+00, %b19 ]
  %31 = tail call i32 @llvm.lrint.i32.f32(float %30)
  %32 = icmp eq i32 %31, 0
  br i1 %32, label %b33, label %b34, !prof !83

b27:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b28:
  %33 = tail call float @llvm.exp2.f32(float %22)
  %34 = fpround float %33 to float
  br label %b26

b31:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b32:
  %35 = and i32 %1, 1
  %36 = icmp eq i32 %35, 0
  %37 = tail call float @llvm.exp2.f32(float %28)
  %38 = fpround float %37 to float
  %39 = fneg float %38
  %40 = select i1 %36, float %38, float %39
  br label %b26

b33:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b34:
  %41 = sdiv i32 16384, %31
  %42 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %10
  %43 = tail call i32 @llvm.smin.i32(i32 %41, i32 255)
  %44 = trunc nsw i32 %43 to i16
  store i16 %44, ptr %42, !tbaa !4
  %45 = add i16 %10, 1
  %46 = add nuw nsw i16 %11, 1
  %exitcond1 = icmp eq i16 %46, 160
  br i1 %exitcond1, label %b17, label %b16

b41:
  %47 = phi i16 [ 319, %20 ], [ %56, %b41 ]
  %48 = phi i16 [ -640, %20 ], [ %55, %b41 ]
  %49 = phi i16 [ %54, %b41 ], [ 0, %20 ]
  %50 = icmp samesign ult i16 %49, 160
  %51 = select i1 %50, i16 %49, i16 %47
  %52 = getelementptr i8, ptr @"FSIN2%", i16 %48
  %53 = getelementptr i8, ptr %52, i16 1920
  store i16 %51, ptr %53, !tbaa !4
  %54 = add nuw nsw i16 %49, 1
  %55 = add nsw i16 %48, 2
  %56 = add nsw i16 %47, -1
  %exitcond3 = icmp eq i16 %55, 0
  br i1 %exitcond3, label %57, label %b41

57:
  br label %b49

b49:
  %58 = phi i16 [ 199, %57 ], [ %68, %b49 ]
  %59 = phi i16 [ -400, %57 ], [ %67, %b49 ]
  %60 = phi i16 [ %66, %b49 ], [ 0, %57 ]
  %61 = icmp samesign ugt i16 %60, 99
  %62 = select i1 %61, i16 %58, i16 %60
  %63 = mul nuw nsw i16 %62, 160
  %64 = getelementptr i8, ptr @"FSIN3%", i16 %59
  %65 = getelementptr i8, ptr %64, i16 1680
  store i16 %63, ptr %65, !tbaa !4
  %66 = add nuw nsw i16 %60, 1
  %67 = add nsw i16 %59, 2
  %68 = add nsw i16 %58, -1
  %exitcond4 = icmp eq i16 %67, 0
  br i1 %exitcond4, label %69, label %b49

69:
  br label %b57

b57:
  %70 = phi i16 [ -3586, %69 ], [ %76, %b57 ]
  %71 = phi i16 [ %75, %b57 ], [ 0, %69 ]
  %72 = tail call i16 @llvm.umin.i16(i16 %71, i16 255)
  %73 = getelementptr i8, ptr @"CD%", i16 %70
  %74 = getelementptr i8, ptr %73, i16 3586
  store i16 %72, ptr %74, !tbaa !4
  %75 = add nuw nsw i16 %71, 1
  %76 = add nsw i16 %70, 2
  %exitcond5 = icmp eq i16 %76, 0
  br i1 %exitcond5, label %77, label %b57

77:
  br label %b65

b65:
  %78 = phi i16 [ -14, %77 ], [ %123, %b65 ]
  %79 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %80 = load float, ptr %79
  %81 = fmul float %80, 3.500000e+01
  %82 = fadd float %81, 2.500000e+01
  %83 = tail call float @llvm.rint.f32(float %82)
  %84 = fcmp olt float %82, %83
  %85 = sitofp i1 %84 to float
  %86 = fadd float %83, %85
  %87 = tail call i16 @llvm.lrint.i16.f32(float %86)
  %88 = getelementptr i8, ptr @"DSX%", i16 %78
  %89 = getelementptr i8, ptr %88, i16 16
  store i16 %87, ptr %89, !tbaa !4
  %90 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %91 = load float, ptr %90
  %92 = fmul float %91, 3.500000e+01
  %93 = fadd float %92, 2.500000e+01
  %94 = tail call float @llvm.rint.f32(float %93)
  %95 = fcmp olt float %93, %94
  %96 = sitofp i1 %95 to float
  %97 = fadd float %94, %96
  %98 = tail call i16 @llvm.lrint.i16.f32(float %97)
  %99 = getelementptr i8, ptr @"DSY%", i16 %78
  %100 = getelementptr i8, ptr %99, i16 16
  store i16 %98, ptr %100, !tbaa !4
  %101 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %102 = load float, ptr %101
  %103 = fmul float %102, 6.400000e+01
  %104 = fadd float %103, 6.400000e+01
  %105 = tail call float @llvm.rint.f32(float %104)
  %106 = fcmp olt float %104, %105
  %107 = sitofp i1 %106 to float
  %108 = fadd float %105, %107
  %109 = tail call i16 @llvm.lrint.i16.f32(float %108)
  %110 = getelementptr i8, ptr @"PSX%", i16 %78
  %111 = getelementptr i8, ptr %110, i16 16
  store i16 %109, ptr %111, !tbaa !4
  %112 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %113 = load float, ptr %112
  %114 = fmul float %113, 5.000000e+01
  %115 = fadd float %114, 5.000000e+01
  %116 = tail call float @llvm.rint.f32(float %115)
  %117 = fcmp olt float %115, %116
  %118 = sitofp i1 %117 to float
  %119 = fadd float %116, %118
  %120 = tail call i16 @llvm.lrint.i16.f32(float %119)
  %121 = getelementptr i8, ptr @"PSY%", i16 %78
  %122 = getelementptr i8, ptr %121, i16 16
  store i16 %120, ptr %122, !tbaa !4
  %123 = add nsw i16 %78, 2
  %exitcond6 = icmp eq i16 %123, 0
  br i1 %exitcond6, label %b66, label %b65

b66:
  %124 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %125 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %126 = inttoptr i16 %124 to ptr addrspace(2), !llrm.descriptor !91
  %127 = addrspacecast ptr addrspace(2) %126 to ptr addrspace(1)
  %128 = getelementptr i8, ptr addrspace(1) %127, i16 %125
  %129 = getelementptr i8, ptr addrspace(1) %128, i16 2
  store i16 1, ptr addrspace(1) %129, !tbaa !64
  %130 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %131 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %132 = inttoptr i16 %130 to ptr addrspace(2), !llrm.descriptor !91
  %133 = addrspacecast ptr addrspace(2) %132 to ptr addrspace(1)
  %134 = getelementptr i8, ptr addrspace(1) %133, i16 %131
  %135 = getelementptr i8, ptr addrspace(1) %134, i16 2
  store i16 1, ptr addrspace(1) %135, !tbaa !66
  %136 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %137 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %138 = inttoptr i16 %136 to ptr addrspace(2), !llrm.descriptor !91
  %139 = addrspacecast ptr addrspace(2) %138 to ptr addrspace(1)
  %140 = getelementptr i8, ptr addrspace(1) %139, i16 %137
  %141 = getelementptr i8, ptr addrspace(1) %140, i16 2
  store i16 1, ptr addrspace(1) %141, !tbaa !68
  br label %b68

b68:
  %142 = phi i16 [ 0, %b66 ], [ %146, %b122 ], [ %146, %b114 ]
  %143 = phi i16 [ 3, %b66 ], [ %251, %b122 ], [ %251, %b114 ]
  %144 = phi i16 [ 0, %b66 ], [ %252, %b122 ], [ %252, %b114 ]
  %145 = phi i16 [ 0, %b66 ], [ %253, %b122 ], [ %253, %b114 ]
  %146 = add nuw nsw i16 %142, 1
  %147 = add i16 %144, 1
  %148 = icmp samesign ult i16 %142, 159
  %149 = icmp eq i16 %147, %143
  %150 = and i1 %148, %149
  br i1 %150, label %b72.thread, label %b72

b72.thread:
  %151 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %152 = load float, ptr %151
  %153 = fmul float %152, 2.500000e+01
  %154 = fadd float %153, 1.000000e+00
  %155 = tail call float @llvm.rint.f32(float %154)
  %156 = fcmp olt float %154, %155
  %157 = sitofp i1 %156 to float
  %158 = fadd float %155, %157
  %159 = tail call i16 @llvm.lrint.i16.f32(float %158)
  %160 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %161 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %162 = inttoptr i16 %160 to ptr addrspace(2), !llrm.descriptor !91
  %163 = addrspacecast ptr addrspace(2) %162 to ptr addrspace(1)
  %164 = getelementptr i8, ptr addrspace(1) %163, i16 %161
  %165 = getelementptr i8, ptr addrspace(1) %164, i16 2
  %166 = getelementptr i8, ptr addrspace(1) %164, i16 4
  %167 = load i16, ptr addrspace(1) %166, !tbaa !64
  store i16 %167, ptr addrspace(1) %165, !tbaa !64
  %168 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %169 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %170 = inttoptr i16 %168 to ptr addrspace(2), !llrm.descriptor !91
  %171 = addrspacecast ptr addrspace(2) %170 to ptr addrspace(1)
  %172 = getelementptr i8, ptr addrspace(1) %171, i16 %169
  %173 = getelementptr i8, ptr addrspace(1) %172, i16 2
  %174 = getelementptr i8, ptr addrspace(1) %172, i16 4
  %175 = load i16, ptr addrspace(1) %174, !tbaa !66
  store i16 %175, ptr addrspace(1) %173, !tbaa !66
  %176 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %177 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %178 = inttoptr i16 %176 to ptr addrspace(2), !llrm.descriptor !91
  %179 = addrspacecast ptr addrspace(2) %178 to ptr addrspace(1)
  %180 = getelementptr i8, ptr addrspace(1) %179, i16 %177
  %181 = getelementptr i8, ptr addrspace(1) %180, i16 2
  %182 = getelementptr i8, ptr addrspace(1) %180, i16 4
  %183 = load i16, ptr addrspace(1) %182, !tbaa !68
  store i16 %183, ptr addrspace(1) %181, !tbaa !68
  %184 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %185 = load float, ptr %184
  %186 = fmul float %185, 6.300000e+01
  %187 = tail call float @llvm.rint.f32(float %186)
  %188 = fcmp olt float %186, %187
  %189 = sitofp i1 %188 to float
  %190 = fadd float %187, %189
  %191 = fadd float %190, 1.000000e+00
  %192 = tail call i16 @llvm.lrint.i16.f32(float %191)
  store i16 %192, ptr addrspace(1) %166, !tbaa !64
  %193 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %194 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %195 = inttoptr i16 %193 to ptr addrspace(2), !llrm.descriptor !91
  %196 = addrspacecast ptr addrspace(2) %195 to ptr addrspace(1)
  %197 = getelementptr i8, ptr addrspace(1) %196, i16 %194
  %198 = getelementptr i8, ptr addrspace(1) %197, i16 4
  %199 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %200 = load float, ptr %199
  %201 = fmul float %200, 6.300000e+01
  %202 = tail call float @llvm.rint.f32(float %201)
  %203 = fcmp olt float %201, %202
  %204 = sitofp i1 %203 to float
  %205 = fadd float %202, %204
  %206 = fadd float %205, 1.000000e+00
  %207 = tail call i16 @llvm.lrint.i16.f32(float %206)
  store i16 %207, ptr addrspace(1) %198, !tbaa !66
  %208 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %209 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %210 = inttoptr i16 %208 to ptr addrspace(2), !llrm.descriptor !91
  %211 = addrspacecast ptr addrspace(2) %210 to ptr addrspace(1)
  %212 = getelementptr i8, ptr addrspace(1) %211, i16 %209
  %213 = getelementptr i8, ptr addrspace(1) %212, i16 4
  %214 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %215 = load float, ptr %214
  %216 = fmul float %215, 6.300000e+01
  %217 = tail call float @llvm.rint.f32(float %216)
  %218 = fcmp olt float %216, %217
  %219 = sitofp i1 %218 to float
  %220 = fadd float %217, %219
  %221 = fadd float %220, 1.000000e+00
  %222 = tail call i16 @llvm.lrint.i16.f32(float %221)
  store i16 %222, ptr addrspace(1) %213, !tbaa !68
  br label %b75

b72:
  %223 = icmp eq i16 %147, %143
  %224 = add nsw i16 %142, -160
  %225 = icmp ult i16 %224, 24
  %226 = and i1 %225, %223
  br i1 %226, label %b73, label %b75

b73:
  %227 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %228 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %229 = inttoptr i16 %227 to ptr addrspace(2), !llrm.descriptor !91
  %230 = addrspacecast ptr addrspace(2) %229 to ptr addrspace(1)
  %231 = getelementptr i8, ptr addrspace(1) %230, i16 %228
  %232 = getelementptr i8, ptr addrspace(1) %231, i16 2
  %233 = getelementptr i8, ptr addrspace(1) %231, i16 4
  %234 = load i16, ptr addrspace(1) %233, !tbaa !64
  store i16 %234, ptr addrspace(1) %232, !tbaa !64
  %235 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %236 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %237 = inttoptr i16 %235 to ptr addrspace(2), !llrm.descriptor !91
  %238 = addrspacecast ptr addrspace(2) %237 to ptr addrspace(1)
  %239 = getelementptr i8, ptr addrspace(1) %238, i16 %236
  %240 = getelementptr i8, ptr addrspace(1) %239, i16 2
  %241 = getelementptr i8, ptr addrspace(1) %239, i16 4
  %242 = load i16, ptr addrspace(1) %241, !tbaa !66
  store i16 %242, ptr addrspace(1) %240, !tbaa !66
  %243 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %244 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %245 = inttoptr i16 %243 to ptr addrspace(2), !llrm.descriptor !91
  %246 = addrspacecast ptr addrspace(2) %245 to ptr addrspace(1)
  %247 = getelementptr i8, ptr addrspace(1) %246, i16 %244
  %248 = getelementptr i8, ptr addrspace(1) %247, i16 2
  %249 = getelementptr i8, ptr addrspace(1) %247, i16 4
  %250 = load i16, ptr addrspace(1) %249, !tbaa !68
  store i16 %250, ptr addrspace(1) %248, !tbaa !68
  store i16 0, ptr addrspace(1) %233, !tbaa !64
  store i16 0, ptr addrspace(1) %241, !tbaa !66
  store i16 0, ptr addrspace(1) %249, !tbaa !68
  br label %b75

b75:
  %251 = phi i16 [ 25, %b73 ], [ %143, %b72 ], [ %159, %b72.thread ]
  %252 = phi i16 [ 0, %b73 ], [ %147, %b72 ], [ 0, %b72.thread ]
  %253 = phi i16 [ 1, %b73 ], [ %145, %b72 ], [ %145, %b72.thread ]
  %254 = icmp samesign ugt i16 %142, 184
  %255 = icmp sge i16 %252, %251
  %256 = and i1 %254, %255
  %257 = icmp ne i16 %253, 0
  %258 = select i1 %256, i1 %257, i1 false
  %259 = icmp samesign ugt i16 %142, 209
  %260 = or i1 %259, %258
  br i1 %260, label %b2, label %b82

b82:
  %261 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %262 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %263 = inttoptr i16 %261 to ptr addrspace(2), !llrm.descriptor !91
  %264 = addrspacecast ptr addrspace(2) %263 to ptr addrspace(1)
  %265 = getelementptr i8, ptr addrspace(1) %264, i16 %262
  %266 = getelementptr i8, ptr addrspace(1) %265, i16 2
  %267 = load i16, ptr addrspace(1) %266, !tbaa !64
  %268 = getelementptr i8, ptr addrspace(1) %265, i16 4
  %269 = load i16, ptr addrspace(1) %268, !tbaa !64
  %270 = sub i16 %269, %267
  %271 = sitofp i16 %270 to float
  %272 = sitofp i16 %251 to float
  %273 = fdiv float %271, %272
  %274 = sitofp i16 %252 to float
  %275 = fmul float %273, %274
  %276 = sitofp i16 %267 to float
  %277 = fadd float %275, %276
  %278 = tail call i16 @llvm.lrint.i16.f32(float %277)
  %279 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %280 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %281 = inttoptr i16 %279 to ptr addrspace(2), !llrm.descriptor !91
  %282 = addrspacecast ptr addrspace(2) %281 to ptr addrspace(1)
  %283 = getelementptr i8, ptr addrspace(1) %282, i16 %280
  %284 = getelementptr i8, ptr addrspace(1) %283, i16 2
  %285 = load i16, ptr addrspace(1) %284, !tbaa !66
  %286 = getelementptr i8, ptr addrspace(1) %283, i16 4
  %287 = load i16, ptr addrspace(1) %286, !tbaa !66
  %288 = sub i16 %287, %285
  %289 = sitofp i16 %288 to float
  %290 = fdiv float %289, %272
  %291 = fmul float %290, %274
  %292 = sitofp i16 %285 to float
  %293 = fadd float %291, %292
  %294 = tail call i16 @llvm.lrint.i16.f32(float %293)
  %295 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %296 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %297 = inttoptr i16 %295 to ptr addrspace(2), !llrm.descriptor !91
  %298 = addrspacecast ptr addrspace(2) %297 to ptr addrspace(1)
  %299 = getelementptr i8, ptr addrspace(1) %298, i16 %296
  %300 = getelementptr i8, ptr addrspace(1) %299, i16 2
  %301 = load i16, ptr addrspace(1) %300, !tbaa !68
  %302 = getelementptr i8, ptr addrspace(1) %299, i16 4
  %303 = load i16, ptr addrspace(1) %302, !tbaa !68
  %304 = sub i16 %303, %301
  %305 = sitofp i16 %304 to float
  %306 = fdiv float %305, %272
  %307 = fmul float %306, %274
  %308 = sitofp i16 %301 to float
  %309 = fadd float %307, %308
  %310 = tail call i16 @llvm.lrint.i16.f32(float %309)
  %311 = tail call i16 @llvm.umax.i16(i16 %278, i16 1)
  %312 = tail call i16 @llvm.umax.i16(i16 %294, i16 1)
  %313 = tail call i16 @llvm.umax.i16(i16 %310, i16 1)
  %314 = sitofp i16 %311 to float
  %315 = fdiv float 6.300000e+01, %314
  %316 = sitofp i16 %312 to float
  %317 = fdiv float 6.300000e+01, %316
  %318 = sitofp i16 %313 to float
  %319 = fdiv float 6.300000e+01, %318
  br label %b96

320:
  %321 = uitofp nneg i16 %146 to float
  br label %b104

b96:
  %322 = phi i16 [ %338, %b100 ], [ 127, %b82 ]
  %323 = phi i16 [ 128, %b82 ], [ %337, %b100 ]
  %tmp = trunc i16 %323 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp) memory(inaccessiblemem: readwrite)
  %324 = icmp samesign ult i16 %323, 192
  br i1 %324, label %b98, label %b99

b98:
  %325 = add i16 %323, -128
  %326 = sitofp i16 %325 to float
  br label %b100

b99:
  %327 = uitofp nneg i16 %322 to float
  br label %b100

b100:
  %sink19 = phi float [ %326, %b98 ], [ %327, %b99 ]
  %328 = fdiv float %sink19, %315
  %329 = tail call i16 @llvm.lrint.i16.f32(float %328)
  %330 = trunc i16 %329 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %330) memory(inaccessiblemem: readwrite)
  %331 = fdiv float %sink19, %317
  %332 = tail call i16 @llvm.lrint.i16.f32(float %331)
  %333 = trunc i16 %332 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %333) memory(inaccessiblemem: readwrite)
  %334 = fdiv float %sink19, %319
  %335 = tail call i16 @llvm.lrint.i16.f32(float %334)
  %336 = trunc i16 %335 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %336) memory(inaccessiblemem: readwrite)
  %337 = add nuw nsw i16 %323, 1
  %338 = add nsw i16 %322, -1
  %exitcond7 = icmp eq i16 %338, -1
  br i1 %exitcond7, label %320, label %b96

b104:
  %339 = phi i16 [ %372, %b109 ], [ -14, %320 ]
  %340 = getelementptr i8, ptr @"DSX%", i16 %339
  %341 = getelementptr i8, ptr %340, i16 16
  %342 = load i16, ptr %341, !tbaa !4
  %343 = sitofp i16 %342 to float
  %344 = fdiv float %321, %343
  %345 = tail call float @llvm.fabs.f32(float %344)
  %346 = fcmp ogt float %345, 0x41E0000000000000
  br i1 %346, label %b106, label %b107, !prof !83

b106:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b107:
  %347 = tail call float @llvm.sin.f32(float %344)
  %348 = getelementptr i8, ptr @"PSX%", i16 %339
  %349 = getelementptr i8, ptr %348, i16 16
  %350 = load i16, ptr %349, !tbaa !4
  %351 = sitofp i16 %350 to float
  %352 = fmul float %347, %351
  %353 = tail call i16 @llvm.lrint.i16.f32(float %352)
  %354 = getelementptr i8, ptr @"XP1%", i16 %339
  %355 = getelementptr i8, ptr %354, i16 16
  store i16 %353, ptr %355, !tbaa !4
  %356 = getelementptr i8, ptr @"DSY%", i16 %339
  %357 = getelementptr i8, ptr %356, i16 16
  %358 = load i16, ptr %357, !tbaa !4
  %359 = sitofp i16 %358 to float
  %360 = fdiv float %321, %359
  %361 = tail call float @llvm.fabs.f32(float %360)
  %362 = fcmp ogt float %361, 0x41E0000000000000
  br i1 %362, label %b108, label %b109, !prof !83

b108:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b109:
  %363 = tail call float @llvm.sin.f32(float %360)
  %364 = getelementptr i8, ptr @"PSY%", i16 %339
  %365 = getelementptr i8, ptr %364, i16 16
  %366 = load i16, ptr %365, !tbaa !4
  %367 = sitofp i16 %366 to float
  %368 = fmul float %363, %367
  %369 = tail call i16 @llvm.lrint.i16.f32(float %368)
  %370 = getelementptr i8, ptr @"YP1%", i16 %339
  %371 = getelementptr i8, ptr %370, i16 16
  store i16 %369, ptr %371, !tbaa !4
  %372 = add nsw i16 %339, 2
  %exitcond8 = icmp eq i16 %372, 0
  br i1 %exitcond8, label %373, label %b104

373:
  br label %b113

b113:
  %374 = phi i16 [ %507, %b119 ], [ 0, %373 ]
  %375 = phi i16 [ %506, %b119 ], [ 0, %373 ]
  %376 = add nuw nsw i16 %375, -24576
  store i16 %376, ptr @b$seg, !tbaa !2
  %377 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 2), !tbaa !4
  %378 = sub i16 %374, %377
  %379 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %378
  %380 = getelementptr i8, ptr %379, i16 1280
  %381 = load i16, ptr %380, !tbaa !4
  store i16 %381, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 2), !tbaa !4
  %382 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 4), !tbaa !4
  %383 = sub i16 %374, %382
  %384 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %383
  %385 = getelementptr i8, ptr %384, i16 1280
  %386 = load i16, ptr %385, !tbaa !4
  store i16 %386, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 4), !tbaa !4
  %387 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 6), !tbaa !4
  %388 = sub i16 %374, %387
  %389 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %388
  %390 = getelementptr i8, ptr %389, i16 1280
  %391 = load i16, ptr %390, !tbaa !4
  store i16 %391, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 6), !tbaa !4
  %392 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 8), !tbaa !4
  %393 = sub i16 %374, %392
  %394 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %393
  %395 = getelementptr i8, ptr %394, i16 1280
  %396 = load i16, ptr %395, !tbaa !4
  store i16 %396, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 8), !tbaa !4
  %397 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 10), !tbaa !4
  %398 = sub i16 %374, %397
  %399 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %398
  %400 = getelementptr i8, ptr %399, i16 1280
  %401 = load i16, ptr %400, !tbaa !4
  store i16 %401, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 10), !tbaa !4
  %402 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 12), !tbaa !4
  %403 = sub i16 %374, %402
  %404 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %403
  %405 = getelementptr i8, ptr %404, i16 1280
  %406 = load i16, ptr %405, !tbaa !4
  store i16 %406, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 12), !tbaa !4
  %407 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 14), !tbaa !4
  %408 = sub i16 %374, %407
  %409 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %408
  %410 = getelementptr i8, ptr %409, i16 1280
  %411 = load i16, ptr %410, !tbaa !4
  store i16 %411, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 14), !tbaa !4
  br label %b118

b114:
  %412 = load i16, ptr @"XIT%", !tbaa !2
  switch i16 %412, label %b68 [
    i16 0, label %b120
    i16 1, label %b2
  ]

b118:
  %413 = phi i16 [ %505, %b118 ], [ 0, %b113 ]
  %414 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 2), !tbaa !4
  %415 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 2), !tbaa !4
  %416 = mul i16 %415, -2
  %417 = shl nuw nsw i16 %413, 1
  %418 = add i16 %416, %417
  %419 = getelementptr i8, ptr @"FSIN2%", i16 %418
  %420 = getelementptr i8, ptr %419, i16 1328
  %421 = load i16, ptr %420, !tbaa !4
  %422 = getelementptr [2 x i8], ptr @"SP%", i16 %414
  %423 = getelementptr [2 x i8], ptr %422, i16 %421
  %424 = load i16, ptr %423, !tbaa !4
  %425 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 4), !tbaa !4
  %426 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 4), !tbaa !4
  %427 = mul i16 %426, -2
  %428 = shl nuw nsw i16 %413, 1
  %429 = add i16 %427, %428
  %430 = getelementptr i8, ptr @"FSIN2%", i16 %429
  %431 = getelementptr i8, ptr %430, i16 1328
  %432 = load i16, ptr %431, !tbaa !4
  %433 = getelementptr [2 x i8], ptr @"SP%", i16 %425
  %434 = getelementptr [2 x i8], ptr %433, i16 %432
  %435 = load i16, ptr %434, !tbaa !4
  %436 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 6), !tbaa !4
  %437 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 6), !tbaa !4
  %438 = mul i16 %437, -2
  %439 = shl nuw nsw i16 %413, 1
  %440 = add i16 %438, %439
  %441 = getelementptr i8, ptr @"FSIN2%", i16 %440
  %442 = getelementptr i8, ptr %441, i16 1328
  %443 = load i16, ptr %442, !tbaa !4
  %444 = getelementptr [2 x i8], ptr @"SP%", i16 %436
  %445 = getelementptr [2 x i8], ptr %444, i16 %443
  %446 = load i16, ptr %445, !tbaa !4
  %447 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 8), !tbaa !4
  %448 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 8), !tbaa !4
  %449 = mul i16 %448, -2
  %450 = shl nuw nsw i16 %413, 1
  %451 = add i16 %449, %450
  %452 = getelementptr i8, ptr @"FSIN2%", i16 %451
  %453 = getelementptr i8, ptr %452, i16 1328
  %454 = load i16, ptr %453, !tbaa !4
  %455 = getelementptr [2 x i8], ptr @"SP%", i16 %447
  %456 = getelementptr [2 x i8], ptr %455, i16 %454
  %457 = load i16, ptr %456, !tbaa !4
  %458 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 10), !tbaa !4
  %459 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 10), !tbaa !4
  %460 = mul i16 %459, -2
  %461 = shl nuw nsw i16 %413, 1
  %462 = add i16 %460, %461
  %463 = getelementptr i8, ptr @"FSIN2%", i16 %462
  %464 = getelementptr i8, ptr %463, i16 1328
  %465 = load i16, ptr %464, !tbaa !4
  %466 = getelementptr [2 x i8], ptr @"SP%", i16 %458
  %467 = getelementptr [2 x i8], ptr %466, i16 %465
  %468 = load i16, ptr %467, !tbaa !4
  %469 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 12), !tbaa !4
  %470 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 12), !tbaa !4
  %471 = mul i16 %470, -2
  %472 = shl nuw nsw i16 %413, 1
  %473 = add i16 %471, %472
  %474 = getelementptr i8, ptr @"FSIN2%", i16 %473
  %475 = getelementptr i8, ptr %474, i16 1328
  %476 = load i16, ptr %475, !tbaa !4
  %477 = getelementptr [2 x i8], ptr @"SP%", i16 %469
  %478 = getelementptr [2 x i8], ptr %477, i16 %476
  %479 = load i16, ptr %478, !tbaa !4
  %480 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 14), !tbaa !4
  %481 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 14), !tbaa !4
  %482 = mul i16 %481, -2
  %483 = shl nuw nsw i16 %413, 1
  %484 = add i16 %482, %483
  %485 = getelementptr i8, ptr @"FSIN2%", i16 %484
  %486 = getelementptr i8, ptr %485, i16 1328
  %487 = load i16, ptr %486, !tbaa !4
  %488 = getelementptr [2 x i8], ptr @"SP%", i16 %480
  %489 = getelementptr [2 x i8], ptr %488, i16 %487
  %490 = load i16, ptr %489, !tbaa !4
  %491 = getelementptr [2 x i8], ptr @"CD%", i16 %424
  %492 = getelementptr [2 x i8], ptr %491, i16 %435
  %493 = getelementptr [2 x i8], ptr %492, i16 %446
  %494 = getelementptr [2 x i8], ptr %493, i16 %457
  %495 = getelementptr [2 x i8], ptr %494, i16 %468
  %496 = getelementptr [2 x i8], ptr %495, i16 %479
  %497 = getelementptr [2 x i8], ptr %496, i16 %490
  %498 = load i16, ptr %497, !tbaa !4
  %499 = trunc i16 %498 to i8
  %500 = load i16, ptr @b$seg, !tbaa !2
  %501 = inttoptr i16 %500 to ptr addrspace(2)
  %502 = addrspacecast ptr addrspace(2) %501 to ptr addrspace(1)
  %503 = getelementptr i8, ptr addrspace(1) %502, i16 24
  %504 = getelementptr i8, ptr addrspace(1) %503, i16 %413
  store volatile i8 %499, ptr addrspace(1) %504
  %505 = add nuw nsw i16 %413, 1
  %exitcond9 = icmp eq i16 %505, 272
  br i1 %exitcond9, label %b119, label %b118

b119:
  %506 = add nuw nsw i16 %375, 20
  %507 = add nuw nsw i16 %374, 1
  %exitcond10 = icmp eq i16 %507, 200
  br i1 %exitcond10, label %b114, label %b113

b120:
  %508 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %509 = icmp eq i8 %508, 1
  br i1 %509, label %b122.thread, label %b122

b122.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b122:
  %510 = icmp eq i16 %412, 1
  br i1 %510, label %b2, label %b68
}

define cc 1000 void @DEEDLINESAX(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 20, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 25, i16 80)
  %1 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %1, i16 -1, i16 0)
  %2 = load i16, ptr @"XIT%", !tbaa !2
  %3 = icmp eq i16 %2, 1
  br i1 %3, label %b2, label %b29

b2:
  ret void

b29:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 25, i16 80)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 60, i16 70)
  %4 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %4, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 60, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 55, i16 30)
  %5 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %5, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 55, i16 30)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 20, i16 20)
  %6 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %6, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 25, i16 25)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 30, i16 60)
  %7 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %7, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 30, i16 60)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 50, i16 65)
  %8 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %8, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 50, i16 65)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 25, i16 25)
  %9 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %9, i16 -1, i16 0)
  %10 = load i16, ptr %0
  %11 = icmp eq i16 %10, 15
  br i1 %11, label %b31, label %b68

b31:
  %12 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %13 = load float, ptr %12
  %14 = fmul float %13, 2.550000e+02
  %15 = tail call float @llvm.rint.f32(float %14)
  %16 = fcmp olt float %14, %15
  %17 = sitofp i1 %16 to float
  %18 = fadd float %15, %17
  %19 = tail call i16 @llvm.lrint.i16.f32(float %18)
  br label %b68

b68:
  %20 = phi i16 [ %19, %b31 ], [ 0, %b29 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 23, i16 23)
  %21 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %20, i16 %21)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 65, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 100, i16 24)
  %22 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %22, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 100, i16 24)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 70, i16 34)
  %23 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %23, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 70, i16 34)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 85, i16 44)
  %24 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %24, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 85, i16 44)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 75, i16 54)
  %25 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %25, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 75, i16 54)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 75, i16 64)
  %26 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %26, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 75, i16 64)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 85, i16 64)
  %27 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %27, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 85, i16 64)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 70, i16 70)
  %28 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %28, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 70, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 65, i16 20)
  %29 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %29, i16 -1, i16 0)
  %30 = load i16, ptr %0
  %31 = icmp eq i16 %30, 15
  br i1 %31, label %b70, label %b119

b70:
  %32 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %33 = load float, ptr %32
  %34 = fmul float %33, 2.550000e+02
  %35 = tail call float @llvm.rint.f32(float %34)
  %36 = fcmp olt float %34, %35
  %37 = sitofp i1 %36 to float
  %38 = fadd float %35, %37
  %39 = tail call i16 @llvm.lrint.i16.f32(float %38)
  br label %b119

b119:
  %40 = phi i16 [ %39, %b70 ], [ 0, %b68 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 66, i16 21)
  %41 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %40, i16 %41)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 110, i16 30)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 130, i16 30)
  %42 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %42, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 130, i16 30)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 110, i16 40)
  %43 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %43, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 110, i16 40)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 110, i16 50)
  %44 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %44, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 110, i16 50)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 125, i16 50)
  %45 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %45, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 125, i16 50)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 125, i16 55)
  %46 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %46, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 125, i16 55)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 110, i16 55)
  %47 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %47, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 110, i16 55)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 110, i16 65)
  %48 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %48, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 110, i16 65)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 120, i16 65)
  %49 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %49, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 120, i16 65)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 120, i16 70)
  %50 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %50, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 120, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 100, i16 70)
  %51 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %51, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 100, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 110, i16 30)
  %52 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %52, i16 -1, i16 0)
  %53 = load i16, ptr %0
  %54 = icmp eq i16 %53, 15
  br i1 %54, label %b121, label %b150

b121:
  %55 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %56 = load float, ptr %55
  %57 = fmul float %56, 2.550000e+02
  %58 = tail call float @llvm.rint.f32(float %57)
  %59 = fcmp olt float %57, %58
  %60 = sitofp i1 %59 to float
  %61 = fadd float %58, %60
  %62 = tail call i16 @llvm.lrint.i16.f32(float %61)
  br label %b150

b150:
  %63 = phi i16 [ %62, %b121 ], [ 0, %b119 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 111, i16 31)
  %64 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %63, i16 %64)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 150, i16 40)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 130, i16 20)
  %65 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %65, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 130, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 140, i16 70)
  %66 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %66, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 140, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 150, i16 40)
  %67 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %67, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 135, i16 30)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 140, i16 60)
  %68 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %68, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 140, i16 60)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 145, i16 40)
  %69 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %69, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 145, i16 40)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 135, i16 30)
  %70 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %70, i16 -1, i16 0)
  %71 = load i16, ptr %0
  %72 = icmp eq i16 %71, 15
  br i1 %72, label %b152, label %b169

b152:
  %73 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %74 = load float, ptr %73
  %75 = fmul float %74, 2.550000e+02
  %76 = tail call float @llvm.rint.f32(float %75)
  %77 = fcmp olt float %75, %76
  %78 = sitofp i1 %77 to float
  %79 = fadd float %76, %78
  %80 = tail call i16 @llvm.lrint.i16.f32(float %79)
  br label %b169

b169:
  %81 = phi i16 [ %80, %b152 ], [ 0, %b150 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 133, i16 25)
  %82 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %81, i16 %82)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 160, i16 30)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 165, i16 70)
  %83 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %83, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 165, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 190, i16 70)
  %84 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %84, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 190, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 175, i16 65)
  %85 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %85, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 175, i16 65)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 160, i16 30)
  %86 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %86, i16 -1, i16 0)
  %87 = load i16, ptr %0
  %88 = icmp eq i16 %87, 15
  br i1 %88, label %b171, label %b204

b171:
  %89 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %90 = load float, ptr %89
  %91 = fmul float %90, 2.550000e+02
  %92 = tail call float @llvm.rint.f32(float %91)
  %93 = fcmp olt float %91, %92
  %94 = sitofp i1 %93 to float
  %95 = fadd float %92, %94
  %96 = tail call i16 @llvm.lrint.i16.f32(float %95)
  br label %b204

b204:
  %97 = phi i16 [ %96, %b171 ], [ 0, %b169 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 164, i16 40)
  %98 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %97, i16 %98)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 180, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 190, i16 60)
  %99 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %99, i16 -1, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 195, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 195, i16 70)
  %100 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %100, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 195, i16 70)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 200, i16 40)
  %101 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %101, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 200, i16 40)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 220, i16 65)
  %102 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %102, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 220, i16 65)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 220, i16 35)
  %103 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %103, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 220, i16 35)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 215, i16 55)
  %104 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %104, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 215, i16 55)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 195, i16 20)
  %105 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %105, i16 -1, i16 0)
  %106 = load i16, ptr %0
  %107 = icmp eq i16 %106, 15
  br i1 %107, label %b206, label %b255

b206:
  %108 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %109 = load float, ptr %108
  %110 = fmul float %109, 2.550000e+02
  %111 = tail call float @llvm.rint.f32(float %110)
  %112 = fcmp olt float %110, %111
  %113 = sitofp i1 %112 to float
  %114 = fadd float %111, %113
  %115 = tail call i16 @llvm.lrint.i16.f32(float %114)
  br label %b255

b255:
  %116 = phi i16 [ %115, %b206 ], [ 0, %b204 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 196, i16 30)
  %117 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %116, i16 %117)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 245, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 225, i16 20)
  %118 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %118, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 225, i16 20)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 225, i16 60)
  %119 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %119, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 225, i16 60)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 250, i16 60)
  %120 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %120, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 250, i16 60)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 250, i16 50)
  %121 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %121, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 250, i16 50)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 230, i16 50)
  %122 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %122, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 230, i16 50)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 230, i16 40)
  %123 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %123, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 230, i16 40)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 240, i16 40)
  %124 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %124, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 240, i16 40)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 240, i16 35)
  %125 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %125, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 240, i16 35)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 228, i16 35)
  %126 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %126, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 228, i16 35)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 230, i16 25)
  %127 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %127, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 230, i16 25)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 245, i16 20)
  %128 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %128, i16 -1, i16 0)
  %129 = load i16, ptr %0
  %130 = icmp eq i16 %129, 15
  br i1 %130, label %b257, label %b286

b257:
  %131 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %132 = load float, ptr %131
  %133 = fmul float %132, 2.550000e+02
  %134 = tail call float @llvm.rint.f32(float %133)
  %135 = fcmp olt float %133, %134
  %136 = sitofp i1 %135 to float
  %137 = fadd float %134, %136
  %138 = tail call i16 @llvm.lrint.i16.f32(float %137)
  br label %b286

b286:
  %139 = phi i16 [ %138, %b257 ], [ 0, %b255 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 227, i16 24)
  %140 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %139, i16 %140)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 300, i16 5)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 260, i16 8)
  %141 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %141, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 260, i16 8)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 290, i16 58)
  %142 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %142, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 290, i16 58)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 250, i16 68)
  %143 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %143, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 250, i16 68)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 305, i16 64)
  %144 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %144, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 305, i16 64)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 270, i16 18)
  %145 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %145, i16 -1, i16 0)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 270, i16 18)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 300, i16 5)
  %146 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %146, i16 -1, i16 0)
  %147 = load i16, ptr %0
  %148 = icmp eq i16 %147, 15
  br i1 %148, label %b288, label %b293

b288:
  %149 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %150 = load float, ptr %149
  %151 = fmul float %150, 2.550000e+02
  %152 = tail call float @llvm.rint.f32(float %151)
  %153 = fcmp olt float %151, %152
  %154 = sitofp i1 %153 to float
  %155 = fadd float %152, %154
  %156 = tail call i16 @llvm.lrint.i16.f32(float %155)
  br label %b293

b293:
  %157 = phi i16 [ %156, %b288 ], [ 0, %b286 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 265, i16 10)
  %158 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PAIN(i16 %157, i16 %158)
  %159 = load i16, ptr %0
  %160 = sdiv i16 %159, 15
  tail call cc 1000 addrspace(1) void @llrm.qb.B$COLR(i16 1, i16 %160, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 1, i16 1, i16 1, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string221)
  br label %161

161:
  %162 = phi i16 [ 0, %b293 ], [ %173, %b308 ]
  %163 = lshr i16 %162, 3
  %164 = uitofp nneg i16 %162 to float
  %165 = fdiv float %164, 4.500000e+01
  %166 = tail call float @llvm.fabs.f32(float %165)
  %167 = tail call float @llvm.sin.f32(float %165)
  %168 = add nuw nsw i16 %162, 100
  br label %b307

b307:
  %169 = phi i16 [ 0, %161 ], [ %191, %b312 ]
  %170 = fcmp ogt float %166, 0x41E0000000000000
  %171 = lshr i16 %169, 3
  %172 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$PNI2(i16 %171, i16 %163)
  br i1 %170, label %b309, label %b310, !prof !83

b308:
  %173 = add nuw nsw i16 %162, 1
  %exitcond1 = icmp eq i16 %173, 64
  br i1 %exitcond1, label %b315, label %161

b309:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b310:
  %174 = uitofp nneg i16 %169 to float
  %175 = fdiv float %174, 4.500000e+01
  %176 = tail call float @llvm.fabs.f32(float %175)
  %177 = fcmp ogt float %176, 0x41E0000000000000
  br i1 %177, label %b311, label %b312, !prof !83

b311:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b312:
  %178 = load i16, ptr %0
  %179 = sitofp i16 %178 to float
  %180 = fmul float %167, %179
  %181 = tail call float @llvm.cos.f32(float %175)
  %182 = fmul float %181, %179
  %183 = fadd float %180, %182
  %184 = shl i16 %178, 1
  %185 = sitofp i16 %184 to float
  %186 = fadd float %183, %185
  %187 = sitofp i16 %172 to float
  %188 = fmul float %186, %187
  %189 = tail call i16 @llvm.lrint.i16.f32(float %188)
  %190 = add i16 %169, 40
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %190, i16 %168)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PSTC(i16 %189)
  %191 = add i16 %190, -39
  %exitcond = icmp eq i16 %191, 256
  br i1 %exitcond, label %b308, label %b307

b315:
  %192 = load i16, ptr %0
  tail call cc 1000 addrspace(1) void @llrm.qb.B$COLR(i16 1, i16 %192, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 22, i16 1, i16 10, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string222)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string223)
  ret void
}

define cc 1000 void @DELAY(ptr dereferenceable(2) nonnull noundef nocapture nofree readnone %0) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" memory(none) willreturn nounwind nofree nosync norecurse {
b1:
  ret void
}

define cc 1000 void @FADEFROMCOLOR(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %2, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %3, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %4, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %5) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree norecurse memory(readwrite, argmem: read) llrm-end-biased {
b1:
  %6 = load i16, ptr %2
  %7 = icmp slt i16 %6, 1
  br i1 %7, label %b2, label %8

8:
  %9 = load i16, ptr %0
  %10 = trunc i16 %9 to i8
  %11 = load i16, ptr %1
  %12 = load i16, ptr %3
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %14 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %15 = inttoptr i16 %13 to ptr addrspace(2), !llrm.descriptor !92
  %16 = addrspacecast ptr addrspace(2) %15 to ptr addrspace(1)
  %17 = uitofp nneg i16 %6 to float
  %18 = sitofp i16 %12 to float
  %19 = load i16, ptr %4
  %20 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %21 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %22 = inttoptr i16 %20 to ptr addrspace(2), !llrm.descriptor !92
  %23 = addrspacecast ptr addrspace(2) %22 to ptr addrspace(1)
  %24 = sitofp i16 %19 to float
  %25 = load i16, ptr %5
  %26 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %27 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %28 = inttoptr i16 %26 to ptr addrspace(2), !llrm.descriptor !92
  %29 = addrspacecast ptr addrspace(2) %28 to ptr addrspace(1)
  %30 = sitofp i16 %25 to float
  %31 = load i16, ptr @"XIT%", !tbaa !2
  %32 = add i16 %11, 1
  %33 = sub i16 %32, %9
  %34 = shl i16 %9, 1
  %35 = add i16 %27, %34
  %36 = getelementptr i8, ptr addrspace(1) %29, i16 %35
  %37 = add i16 %21, %34
  %38 = getelementptr i8, ptr addrspace(1) %23, i16 %37
  %39 = add i16 %14, %34
  %40 = getelementptr i8, ptr addrspace(1) %16, i16 %39
  br label %b6

b2:
  ret void

b3:
  %41 = icmp eq i16 %44, %6
  br i1 %41, label %b2, label %42

42:
  %43 = add nuw i16 %44, 1
  br label %b6

b6:
  %44 = phi i16 [ 1, %8 ], [ %43, %42 ]
  %45 = icmp sgt i16 %9, %11
  tail call void @llrm.ia16.out.i8(i16 968, i8 %10) memory(inaccessiblemem: readwrite)
  br i1 %45, label %b12, label %46

46:
  %47 = uitofp nneg i16 %44 to float
  br label %b11

b11:
  %48 = phi ptr addrspace(1) [ %79, %b11 ], [ %40, %46 ]
  %49 = phi ptr addrspace(1) [ %78, %b11 ], [ %38, %46 ]
  %50 = phi ptr addrspace(1) [ %77, %b11 ], [ %36, %46 ]
  %51 = phi i16 [ %76, %b11 ], [ %33, %46 ]
  %52 = load i16, ptr addrspace(1) %48, !tbaa !64
  %53 = sub i16 %52, %12
  %54 = sitofp i16 %53 to float
  %55 = fdiv float %54, %17
  %56 = fmul float %55, %47
  %57 = fadd float %56, %18
  %58 = tail call i16 @llvm.lrint.i16.f32(float %57)
  %59 = trunc i16 %58 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %59) memory(inaccessiblemem: readwrite)
  %60 = load i16, ptr addrspace(1) %49, !tbaa !66
  %61 = sub i16 %60, %19
  %62 = sitofp i16 %61 to float
  %63 = fdiv float %62, %17
  %64 = fmul float %63, %47
  %65 = fadd float %64, %24
  %66 = tail call i16 @llvm.lrint.i16.f32(float %65)
  %67 = trunc i16 %66 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %67) memory(inaccessiblemem: readwrite)
  %68 = load i16, ptr addrspace(1) %50, !tbaa !68
  %69 = sub i16 %68, %25
  %70 = sitofp i16 %69 to float
  %71 = fdiv float %70, %17
  %72 = fmul float %71, %47
  %73 = fadd float %72, %30
  %74 = tail call i16 @llvm.lrint.i16.f32(float %73)
  %75 = trunc i16 %74 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %75) memory(inaccessiblemem: readwrite)
  %76 = add i16 %51, -1
  %77 = getelementptr i8, ptr addrspace(1) %50, i16 2
  %78 = getelementptr i8, ptr addrspace(1) %49, i16 2
  %79 = getelementptr i8, ptr addrspace(1) %48, i16 2
  %80 = icmp eq i16 %76, 0
  br i1 %80, label %b12, label %b11

b12:
  %81 = icmp eq i16 %31, 0
  br i1 %81, label %b13, label %b15

b13:
  %82 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %83 = icmp eq i8 %82, 1
  br i1 %83, label %b15.thread, label %b3

b15.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b15:
  %84 = icmp eq i16 %31, 1
  %85 = icmp eq i16 %44, %6
  %or.cond = select i1 %84, i1 true, i1 %85
  br i1 %or.cond, label %b2, label %42
}

define cc 1000 void @FADETOCOLOR(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %2, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %3, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %4, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %5) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree norecurse memory(readwrite, argmem: read) llrm-end-biased {
b1:
  %6 = load i16, ptr %2
  %7 = icmp slt i16 %6, 1
  br i1 %7, label %b2, label %8

8:
  %9 = load i16, ptr %0
  %10 = trunc i16 %9 to i8
  %11 = load i16, ptr %1
  %12 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %14 = inttoptr i16 %12 to ptr addrspace(2), !llrm.descriptor !93
  %15 = addrspacecast ptr addrspace(2) %14 to ptr addrspace(1)
  %16 = load i16, ptr %3
  %17 = uitofp nneg i16 %6 to float
  %18 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %19 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %20 = inttoptr i16 %18 to ptr addrspace(2), !llrm.descriptor !93
  %21 = addrspacecast ptr addrspace(2) %20 to ptr addrspace(1)
  %22 = load i16, ptr %4
  %23 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %24 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %25 = inttoptr i16 %23 to ptr addrspace(2), !llrm.descriptor !93
  %26 = addrspacecast ptr addrspace(2) %25 to ptr addrspace(1)
  %27 = load i16, ptr %5
  %28 = load i16, ptr @"XIT%", !tbaa !2
  %29 = add i16 %11, 1
  %30 = sub i16 %29, %9
  %31 = shl i16 %9, 1
  %32 = add i16 %24, %31
  %33 = getelementptr i8, ptr addrspace(1) %26, i16 %32
  %34 = add i16 %19, %31
  %35 = getelementptr i8, ptr addrspace(1) %21, i16 %34
  %36 = add i16 %13, %31
  %37 = getelementptr i8, ptr addrspace(1) %15, i16 %36
  br label %b6

b2:
  ret void

b3:
  %38 = icmp eq i16 %41, %6
  br i1 %38, label %b2, label %39

39:
  %40 = add nuw i16 %41, 1
  br label %b6

b6:
  %41 = phi i16 [ 1, %8 ], [ %40, %39 ]
  %42 = icmp sgt i16 %9, %11
  tail call void @llrm.ia16.out.i8(i16 968, i8 %10) memory(inaccessiblemem: readwrite)
  br i1 %42, label %b12, label %43

43:
  %44 = uitofp nneg i16 %41 to float
  br label %b11

b11:
  %45 = phi ptr addrspace(1) [ %79, %b11 ], [ %37, %43 ]
  %46 = phi ptr addrspace(1) [ %78, %b11 ], [ %35, %43 ]
  %47 = phi ptr addrspace(1) [ %77, %b11 ], [ %33, %43 ]
  %48 = phi i16 [ %76, %b11 ], [ %30, %43 ]
  %49 = load i16, ptr addrspace(1) %45, !tbaa !64
  %50 = sub i16 %16, %49
  %51 = sitofp i16 %50 to float
  %52 = fdiv float %51, %17
  %53 = fmul float %52, %44
  %54 = sitofp i16 %49 to float
  %55 = fadd float %53, %54
  %56 = tail call i16 @llvm.lrint.i16.f32(float %55)
  %57 = trunc i16 %56 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %57) memory(inaccessiblemem: readwrite)
  %58 = load i16, ptr addrspace(1) %46, !tbaa !66
  %59 = sub i16 %22, %58
  %60 = sitofp i16 %59 to float
  %61 = fdiv float %60, %17
  %62 = fmul float %61, %44
  %63 = sitofp i16 %58 to float
  %64 = fadd float %62, %63
  %65 = tail call i16 @llvm.lrint.i16.f32(float %64)
  %66 = trunc i16 %65 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %66) memory(inaccessiblemem: readwrite)
  %67 = load i16, ptr addrspace(1) %47, !tbaa !68
  %68 = sub i16 %27, %67
  %69 = sitofp i16 %68 to float
  %70 = fdiv float %69, %17
  %71 = fmul float %70, %44
  %72 = sitofp i16 %67 to float
  %73 = fadd float %71, %72
  %74 = tail call i16 @llvm.lrint.i16.f32(float %73)
  %75 = trunc i16 %74 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %75) memory(inaccessiblemem: readwrite)
  %76 = add i16 %48, -1
  %77 = getelementptr i8, ptr addrspace(1) %47, i16 2
  %78 = getelementptr i8, ptr addrspace(1) %46, i16 2
  %79 = getelementptr i8, ptr addrspace(1) %45, i16 2
  %80 = icmp eq i16 %76, 0
  br i1 %80, label %b12, label %b11

b12:
  %81 = icmp eq i16 %28, 0
  br i1 %81, label %b13, label %b15

b13:
  %82 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %83 = icmp eq i8 %82, 1
  br i1 %83, label %b15.thread, label %b3

b15.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b15:
  %84 = icmp eq i16 %28, 1
  %85 = icmp eq i16 %41, %6
  %or.cond = select i1 %84, i1 true, i1 %85
  br i1 %or.cond, label %b2, label %39
}

define cc 1000 void @GETMAP(ptr dereferenceable(4) nonnull noundef %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr nonnull %0, i16 1, i16 -1, i16 32)
  %1 = addrspacecast ptr %0 to ptr addrspace(1)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET4(i16 1, i32 1, ptr addrspace(1) %1, i16 0)
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 2
  %data2 = load ptr, ptr %2
  %byte2 = load i8, ptr %data2
  %3 = zext i8 %byte2 to i16
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET4(i16 1, i32 2, ptr addrspace(1) %1, i16 0)
  %data1 = load ptr, ptr %2
  %byte1 = load i8, ptr %data1
  %4 = zext i8 %byte1 to i16
  %5 = icmp ne i16 %4, 0
  %6 = icmp ne i16 %3, 0
  %or.cond = select i1 %5, i1 %6, i1 false
  br i1 %or.cond, label %7, label %b6

7:
  %8 = mul nsw i16 %3, -2
  %9 = shl nuw nsw i16 %3, 1
  %10 = getelementptr i8, ptr @"CD%", i16 %9
  br label %11

11:
  %12 = phi ptr [ %10, %7 ], [ %24, %b11 ]
  %13 = phi i16 [ %23, %b11 ], [ 0, %7 ]
  %14 = phi i16 [ %17, %b11 ], [ 2, %7 ]
  br label %b10

b6:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 0)
  ret void

b10:
  %15 = phi i16 [ %22, %b10 ], [ %8, %11 ]
  %16 = phi i16 [ %14, %11 ], [ %17, %b10 ]
  %17 = add i16 %16, 1
  %18 = sext i16 %17 to i32
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET4(i16 1, i32 %18, ptr addrspace(1) %1, i16 0)
  %19 = getelementptr inbounds i8, ptr %0, i16 2
  %data = load ptr, ptr %19
  %byte = load i8, ptr %data
  %20 = zext i8 %byte to i16
  %21 = getelementptr i8, ptr %12, i16 %15
  store i16 %20, ptr %21, !tbaa !4
  %22 = add nsw i16 %15, 2
  %exitcond = icmp eq i16 %22, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %23 = add nuw nsw i16 %13, 1
  %24 = getelementptr i8, ptr %12, i16 64
  %exitcond1 = icmp eq i16 %23, %4
  br i1 %exitcond1, label %b6, label %11
}

define cc 1000 void @GETPAL() addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: write) nounwind nofree norecurse llrm-end-biased {
b1:
  tail call void @llrm.ia16.out.i8(i16 967, i8 0) memory(inaccessiblemem: readwrite)
  %0 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %1 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %2 = inttoptr i16 %0 to ptr addrspace(2), !llrm.descriptor !94
  %3 = addrspacecast ptr addrspace(2) %2 to ptr addrspace(1)
  %4 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %5 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %6 = inttoptr i16 %4 to ptr addrspace(2), !llrm.descriptor !94
  %7 = addrspacecast ptr addrspace(2) %6 to ptr addrspace(1)
  %8 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %9 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %10 = inttoptr i16 %8 to ptr addrspace(2), !llrm.descriptor !94
  %11 = addrspacecast ptr addrspace(2) %10 to ptr addrspace(1)
  %12 = getelementptr i8, ptr addrspace(1) %11, i16 512
  %13 = getelementptr i8, ptr addrspace(1) %12, i16 %9
  %14 = getelementptr i8, ptr addrspace(1) %7, i16 512
  %15 = getelementptr i8, ptr addrspace(1) %14, i16 %5
  %16 = getelementptr i8, ptr addrspace(1) %3, i16 512
  %17 = getelementptr i8, ptr addrspace(1) %16, i16 %1
  br label %b5

b5:
  %18 = phi i16 [ %28, %b5 ], [ -512, %b1 ]
  %19 = getelementptr i8, ptr addrspace(1) %17, i16 %18
  %20 = tail call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %21 = zext i8 %20 to i16
  store i16 %21, ptr addrspace(1) %19, !tbaa !64
  %22 = getelementptr i8, ptr addrspace(1) %15, i16 %18
  %23 = tail call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %24 = zext i8 %23 to i16
  store i16 %24, ptr addrspace(1) %22, !tbaa !66
  %25 = getelementptr i8, ptr addrspace(1) %13, i16 %18
  %26 = tail call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %27 = zext i8 %26 to i16
  store i16 %27, ptr addrspace(1) %25, !tbaa !68
  %28 = add nsw i16 %18, 2
  %exitcond = icmp eq i16 %28, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @INITCROSFADEPICS(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1) addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca [4 x i8]
  %3 = alloca [4 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull %2, i8 0, i16 4, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %3, i8 0, i16 4, i1 false)
  br label %4

4:
  %5 = phi i16 [ 0, %b1 ], [ 10, %b11 ]
  %6 = shl nuw nsw i16 %5, 2
  %7 = mul nuw nsw i16 %5, 320
  %8 = or disjoint i16 %7, -24576
  br label %b10

b6:
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %2)
  ret void

9:
  %10 = add nuw nsw i16 %11, 16
  %exitcond2 = icmp eq i16 %18, 20
  br i1 %exitcond2, label %b11, label %b10

b10:
  %11 = phi i16 [ %10, %9 ], [ 0, %4 ]
  %12 = phi i16 [ 0, %4 ], [ %18, %9 ]
  %13 = load i16, ptr %0
  %14 = add i16 %13, %6
  %15 = shl i16 %14, 2
  %16 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %17 = getelementptr i8, ptr %16, i16 %15
  %18 = add nuw nsw i16 %12, 1
  %19 = call cc 1000 addrspace(1) ptr @llrm.qb.B$FMID(ptr %17, i16 %18, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr %19, ptr nonnull %3)
  %20 = load i16, ptr %1
  %21 = add i16 %20, %6
  %22 = shl i16 %21, 2
  %23 = load ptr, ptr getelementptr inbounds nuw (i8, ptr @TEXT$, i16 10), !tbaa !2
  %24 = getelementptr i8, ptr %23, i16 %22
  %25 = call cc 1000 addrspace(1) ptr @llrm.qb.B$FMID(ptr %24, i16 %18, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr %25, ptr nonnull %2)
  br label %b15

b11:
  %26 = icmp eq i16 %5, 0
  br i1 %26, label %4, label %b6

b15:
  %27 = phi i16 [ %71, %b21 ], [ 0, %b10 ]
  %28 = phi i16 [ 0, %b10 ], [ %70, %b21 ]
  %29 = add nuw nsw i16 %8, %28
  store i16 %29, ptr @b$seg, !tbaa !2
  br label %b20

b20:
  %30 = phi i16 [ %69, %b20 ], [ %27, %b15 ]
  %31 = phi i16 [ %68, %b20 ], [ %11, %b15 ]
  %32 = phi i16 [ %67, %b20 ], [ 16, %b15 ]
  %33 = getelementptr inbounds i8, ptr %3, i16 2
  %data1 = load ptr, ptr %33
  %byte1 = load i8, ptr %data1
  %34 = zext i8 %byte1 to i16
  %35 = shl nuw nsw i16 %34, 1
  %36 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FPOS%", i16 2), !tbaa !2
  %37 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !95
  %38 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 %35
  %40 = load i16, ptr addrspace(1) %39, !tbaa !10
  %41 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FONTS%", i16 2), !tbaa !2
  %42 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"FONTS%", i16 10), !tbaa !2
  %43 = inttoptr i16 %41 to ptr addrspace(2), !llrm.descriptor !95
  %44 = addrspacecast ptr addrspace(2) %43 to ptr addrspace(1)
  %45 = shl i16 %40, 9
  %46 = add i16 %42, %45
  %47 = getelementptr i8, ptr addrspace(1) %44, i16 %46
  %48 = getelementptr i8, ptr addrspace(1) %47, i16 %30
  %49 = load i16, ptr addrspace(1) %48, !tbaa !14
  %50 = getelementptr inbounds i8, ptr %2, i16 2
  %data = load ptr, ptr %50
  %byte = load i8, ptr %data
  %51 = zext i8 %byte to i16
  %52 = shl nuw nsw i16 %51, 1
  %53 = getelementptr i8, ptr addrspace(1) %38, i16 %52
  %54 = load i16, ptr addrspace(1) %53, !tbaa !10
  %55 = shl i16 %54, 9
  %56 = add i16 %42, %55
  %57 = getelementptr i8, ptr addrspace(1) %44, i16 %56
  %58 = getelementptr i8, ptr addrspace(1) %57, i16 %30
  %59 = load i16, ptr addrspace(1) %58, !tbaa !14
  %60 = shl i16 %59, 4
  %61 = or i16 %60, %49
  %62 = trunc i16 %61 to i8
  %63 = load i16, ptr @b$seg, !tbaa !2
  %64 = inttoptr i16 %63 to ptr addrspace(2)
  %65 = addrspacecast ptr addrspace(2) %64 to ptr addrspace(1)
  %66 = getelementptr i8, ptr addrspace(1) %65, i16 %31
  store volatile i8 %62, ptr addrspace(1) %66
  %67 = add nsw i16 %32, -1
  %68 = add nuw nsw i16 %31, 1
  %69 = add nuw nsw i16 %30, 2
  %exitcond = icmp eq i16 %67, 0
  br i1 %exitcond, label %b21, label %b20

b21:
  %70 = add nuw nsw i16 %28, 20
  %71 = add nuw nsw i16 %27, 32
  %exitcond1 = icmp eq i16 %70, 320
  br i1 %exitcond1, label %9, label %b15
}

define cc 1000 void @INTERSECTIONS() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = load i16, ptr @"PA%", !tbaa !2
  %1 = sitofp i16 %0 to float
  %2 = fadd float %1, 0x40401999A0000000
  %3 = fpround float %2 to float
  %4 = fcmp ogt float %3, 3.600000e+02
  br i1 %4, label %b5, label %b7

5:
  %6 = add i16 %83, %92
  br label %b2

7:
  %8 = add i16 %83, %92
  br label %b2

b2:
  %9 = phi i16 [ %55, %b59 ], [ %55, %7 ], [ %55, %5 ], [ %42, %b11 ], [ %42, %b11 ], [ %42, %b11 ], [ %55, %b27 ]
  %10 = phi i16 [ %91, %5 ], [ %91, %7 ], [ %91, %b59 ], [ %41, %b11 ], [ %41, %b11 ], [ %41, %b11 ], [ %66, %b27 ]
  %11 = phi i16 [ %6, %5 ], [ %8, %7 ], [ %92, %b59 ], [ %40, %b11 ], [ %40, %b11 ], [ %40, %b11 ], [ %55, %b27 ]
  %12 = phi i16 [ %83, %b59 ], [ %83, %7 ], [ %83, %5 ], [ %39, %b11 ], [ %39, %b11 ], [ %39, %b11 ], [ %39, %b27 ]
  switch i16 %49, label %b83 [
    i16 270, label %b3
    i16 90, label %b3
  ]

b3:
  %13 = phi i16 [ %9, %b2 ], [ %9, %b2 ], [ %130, %b92 ], [ %130, %b118 ]
  %14 = phi i16 [ %10, %b2 ], [ %10, %b2 ], [ %119, %b92 ], [ %151, %b118 ]
  %15 = phi i16 [ %11, %b2 ], [ %11, %b2 ], [ %130, %b92 ], [ %152, %b118 ]
  %16 = phi i16 [ %12, %b2 ], [ %12, %b2 ], [ %12, %b92 ], [ %148, %b118 ]
  %17 = fsub float %1, %48
  %18 = fdiv float %17, 0x404CA66660000000
  %19 = tail call float @llvm.fabs.f32(float %18)
  %20 = fcmp ogt float %19, 0x41E0000000000000
  br i1 %20, label %b129, label %b130, !prof !83

b5:
  %21 = sub i16 360, %0
  %22 = sitofp i16 %21 to float
  %23 = fsub float 0x40401999A0000000, %22
  %24 = fpround float %23 to float
  br label %b7

b7:
  %25 = phi float [ %24, %b5 ], [ %3, %b1 ]
  %26 = load float, ptr @"RA!", align 4, !tbaa !2
  %27 = load i16, ptr @"PY%", !tbaa !2
  %28 = sdiv i16 %27, 64
  %29 = shl nsw i16 %28, 6
  %30 = add i16 %29, 64
  %31 = add i16 %29, -1
  %32 = load i16, ptr @"PX%", !tbaa !2
  %33 = sitofp i16 %32 to float
  %34 = sdiv i16 %32, 64
  %35 = shl nsw i16 %34, 6
  %36 = sitofp i16 %27 to float
  %37 = load i16, ptr @"DPP%", !tbaa !2
  %38 = sitofp i16 %37 to float
  br label %b11

b11:
  %39 = phi i16 [ 0, %b7 ], [ %16, %b130 ]
  %40 = phi i16 [ 0, %b7 ], [ %15, %b130 ]
  %41 = phi i16 [ 0, %b7 ], [ %14, %b130 ]
  %42 = phi i16 [ 0, %b7 ], [ %13, %b130 ]
  %43 = phi float [ %25, %b7 ], [ %48, %b130 ]
  %44 = phi i16 [ 0, %b7 ], [ %207, %b130 ]
  %45 = fsub float %43, %26
  %46 = fpround float %45 to float
  %47 = fcmp olt float %46, 0.000000e+00
  %48 = select i1 %47, float 0x40766CCCC0000000, float %46
  %49 = tail call i16 @llvm.lrint.i16.f32(float %48)
  switch i16 %49, label %b18 [
    i16 360, label %b2
    i16 180, label %b2
    i16 0, label %b2
  ]

b12:
  ret void

b18:
  %50 = add i16 %49, -1
  %51 = icmp ult i16 %50, 179
  br i1 %51, label %b22, label %b21

b21:
  %52 = add i16 %49, -181
  %53 = icmp ult i16 %52, 179
  %54 = select i1 %53, i16 %30, i16 %42
  br label %b22

b22:
  %55 = phi i16 [ %54, %b21 ], [ %31, %b18 ]
  %56 = fdiv float %48, 0x404CA66660000000
  %57 = tail call float @llvm.fabs.f32(float %56)
  %58 = fcmp ogt float %57, 0x41E0000000000000
  br i1 %58, label %b26, label %b27, !prof !83

b26:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b27:
  %59 = sub i16 %27, %55
  %60 = tail call float @llvm.sin.f32(float %56)
  %61 = tail call float @llvm.cos.f32(float %56)
  %62 = fdiv float %60, %61
  %63 = sitofp i16 %59 to float
  %64 = fdiv float %63, %62
  %65 = fadd float %64, %33
  %66 = tail call i16 @llvm.lrint.i16.f32(float %65)
  %67 = sdiv i16 %66, 64
  %68 = sdiv i16 %55, 64
  %69 = tail call i16 @llvm.smax.i16(i16 %67, i16 0)
  %70 = tail call i16 @llvm.umin.i16(i16 %69, i16 31)
  %71 = tail call i16 @llvm.smax.i16(i16 %68, i16 0)
  %72 = tail call i16 @llvm.umin.i16(i16 %71, i16 31)
  %73 = getelementptr inbounds nuw [2 x i8], ptr @"MUL32%", i16 %72
  %74 = load i16, ptr %73, !tbaa !4
  %75 = getelementptr [2 x i8], ptr @"CD%", i16 %74
  %76 = getelementptr [2 x i8], ptr %75, i16 %70
  %77 = load i16, ptr %76, !tbaa !4
  %78 = icmp eq i16 %77, 1
  br i1 %78, label %b2, label %b42

b42:
  %79 = icmp ult i16 %50, 179
  br i1 %79, label %b51, label %b45

b45:
  %80 = add i16 %49, -181
  %81 = icmp ult i16 %80, 179
  %82 = select i1 %81, i16 64, i16 %39
  br label %b51

b51:
  %83 = phi i16 [ %82, %b45 ], [ -64, %b42 ]
  %84 = sub i16 0, %83
  %85 = sitofp i16 %84 to float
  %86 = fdiv float %85, %62
  %87 = tail call i16 @llvm.lrint.i16.f32(float %86)
  %88 = tail call i16 @llvm.smax.i16(i16 %87, i16 -2048)
  %89 = tail call i16 @llvm.smin.i16(i16 %88, i16 2048)
  %90 = add i16 %66, %89
  br label %b59

b59:
  %91 = phi i16 [ %115, %b67 ], [ %90, %b51 ]
  %92 = phi i16 [ %55, %b51 ], [ %95, %b67 ]
  %93 = add i16 %91, -2049
  %94 = icmp ult i16 %93, -4097
  br i1 %94, label %b2, label %b63

b63:
  %95 = add i16 %92, %83
  %96 = add i16 %83, %92
  %97 = add i16 %96, -2049
  %98 = icmp ult i16 %97, -4097
  br i1 %98, label %5, label %b67

b67:
  %99 = sdiv i16 %91, 64
  %100 = sdiv i16 %96, 64
  %101 = tail call i16 @llvm.smax.i16(i16 %99, i16 0)
  %102 = tail call i16 @llvm.umin.i16(i16 %101, i16 31)
  %103 = tail call i16 @llvm.smax.i16(i16 %100, i16 0)
  %104 = tail call i16 @llvm.umin.i16(i16 %103, i16 31)
  %105 = getelementptr inbounds nuw [2 x i8], ptr @"MUL32%", i16 %104
  %106 = load i16, ptr %105, !tbaa !4
  %107 = getelementptr [2 x i8], ptr @"CD%", i16 %106
  %108 = getelementptr [2 x i8], ptr %107, i16 %102
  %109 = load i16, ptr %108, !tbaa !4
  %110 = icmp eq i16 %109, 1
  %111 = icmp sgt i16 %91, 1983
  %112 = or i1 %111, %110
  %113 = icmp sgt i16 %96, 1983
  %114 = or i1 %113, %112
  %115 = add i16 %91, %89
  br i1 %114, label %7, label %b59

b83:
  %116 = add i16 %49, -271
  %117 = icmp ult i16 %116, -181
  %118 = select i1 %117, i16 64, i16 -1
  %119 = add i16 %35, %118
  %120 = fdiv float %48, 0x404CA66660000000
  %121 = tail call float @llvm.fabs.f32(float %120)
  %122 = fcmp ogt float %121, 0x41E0000000000000
  br i1 %122, label %b91, label %b92, !prof !83

b91:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b92:
  %123 = sub i16 %119, %32
  %124 = tail call float @llvm.sin.f32(float %120)
  %125 = tail call float @llvm.cos.f32(float %120)
  %126 = fdiv float %124, %125
  %127 = sitofp i16 %123 to float
  %128 = fmul float %126, %127
  %129 = fsub float %36, %128
  %130 = tail call i16 @llvm.lrint.i16.f32(float %129)
  %131 = sdiv i16 %119, 64
  %132 = sdiv i16 %130, 64
  %133 = tail call i16 @llvm.smax.i16(i16 %131, i16 0)
  %134 = tail call i16 @llvm.umin.i16(i16 %133, i16 31)
  %135 = tail call i16 @llvm.smax.i16(i16 %132, i16 0)
  %136 = tail call i16 @llvm.umin.i16(i16 %135, i16 31)
  %137 = getelementptr inbounds nuw [2 x i8], ptr @"MUL32%", i16 %136
  %138 = load i16, ptr %137, !tbaa !4
  %139 = getelementptr [2 x i8], ptr @"CD%", i16 %138
  %140 = getelementptr [2 x i8], ptr %139, i16 %134
  %141 = load i16, ptr %140, !tbaa !4
  %142 = icmp eq i16 %141, 1
  br i1 %142, label %b3, label %b107

b107:
  %143 = icmp ult i16 %116, -181
  %144 = select i1 %143, i16 -64, i16 64
  %145 = select i1 %143, i16 64, i16 -64
  %146 = sitofp i16 %144 to float
  %147 = fmul float %126, %146
  %148 = tail call i16 @llvm.lrint.i16.f32(float %147)
  br label %b118

b118:
  %149 = phi i16 [ %119, %b107 ], [ %151, %b118 ]
  %150 = phi i16 [ %130, %b107 ], [ %152, %b118 ]
  %151 = add i16 %149, %145
  %152 = add i16 %150, %148
  %153 = sdiv i16 %151, 64
  %154 = sdiv i16 %152, 64
  %155 = add i16 %151, -2048
  %156 = icmp ult i16 %155, -2111
  %spec.store.select14 = select i1 %156, i16 31, i16 %153
  %157 = add i16 %152, -2048
  %158 = icmp ult i16 %157, -2111
  %spec.store.select15 = select i1 %158, i16 31, i16 %154
  %159 = getelementptr inbounds [2 x i8], ptr @"MUL32%", i16 %spec.store.select15
  %160 = load i16, ptr %159, !tbaa !4
  %161 = getelementptr [2 x i8], ptr @"CD%", i16 %160
  %162 = getelementptr [2 x i8], ptr %161, i16 %spec.store.select14
  %163 = load i16, ptr %162, !tbaa !4
  %164 = icmp eq i16 %163, 1
  %165 = icmp eq i16 %spec.store.select14, 31
  %166 = or i1 %164, %165
  %167 = icmp eq i16 %spec.store.select15, 31
  %168 = or i1 %166, %167
  br i1 %168, label %b3, label %b118

b129:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b130:
  %169 = sub i16 %32, %10
  %170 = sitofp i16 %169 to float
  %171 = fmul float %170, %170
  %172 = sub i16 %27, %11
  %173 = sitofp i16 %172 to float
  %174 = fmul float %173, %173
  %175 = fadd float %171, %174
  %176 = tail call float @llvm.sqrt.f32(float %175)
  %177 = tail call i16 @llvm.lrint.i16.f32(float %176)
  %178 = sub i16 %32, %14
  %179 = sitofp i16 %178 to float
  %180 = fmul float %179, %179
  %181 = sub i16 %27, %15
  %182 = sitofp i16 %181 to float
  %183 = fmul float %182, %182
  %184 = fadd float %180, %183
  %185 = tail call float @llvm.sqrt.f32(float %184)
  %186 = tail call i16 @llvm.lrint.i16.f32(float %185)
  %187 = tail call i16 @llvm.smin.i16(i16 %177, i16 %186)
  %188 = tail call float @llvm.cos.f32(float %18)
  %189 = sitofp i16 %187 to float
  %190 = fmul float %188, %189
  %191 = tail call i16 @llvm.lrint.i16.f32(float %190)
  %192 = sitofp i16 %191 to float
  %193 = fdiv float %38, %192
  %194 = fmul float %193, 6.400000e+01
  %195 = tail call i16 @llvm.lrint.i16.f32(float %194)
  %196 = tail call i16 @llvm.smin.i16(i16 %195, i16 200)
  %197 = sdiv i16 %191, -2
  %198 = add nsw i16 %197, 254
  %199 = getelementptr inbounds nuw [2 x i8], ptr @"SC%", i16 %44
  %200 = icmp sgt i16 %191, 509
  %201 = select i1 %200, i16 0, i16 %198
  store i16 %201, ptr %199, !tbaa !4
  %202 = sub i16 200, %196
  %203 = sdiv i16 %202, 2
  %204 = getelementptr inbounds nuw [2 x i8], ptr @"SLA%", i16 %44
  store i16 %203, ptr %204, !tbaa !4
  %205 = add i16 %203, %196
  %206 = getelementptr inbounds nuw [2 x i8], ptr @"SLB%", i16 %44
  store i16 %205, ptr %206, !tbaa !4
  %207 = add nuw nsw i16 %44, 1
  %exitcond = icmp eq i16 %207, 320
  br i1 %exitcond, label %b12, label %b11
}

define cc 1000 void @KEYACTION() addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" memory(write, argmem: none, inaccessiblemem: readwrite) willreturn nounwind nofree norecurse {
b1:
  %0 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %1 = icmp eq i8 %0, 1
  br i1 %1, label %b2, label %b4

b2:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b4

b4:
  ret void
}

define cc 1000 void @LOAD3DRECORD() addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = load i16, ptr @"GGI%", !tbaa !2
  %1 = load i16, ptr @"GI%", !tbaa !2
  %2 = icmp slt i16 %0, %1
  br i1 %2, label %b2, label %b3

b2:
  %3 = add nsw i16 %0, 1
  br label %b4

b3:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 2, ptr addrspace(1) addrspacecast (ptr @GI$ to ptr addrspace(1)), i16 0)
  %data1 = load ptr, ptr getelementptr (i8, ptr @GI$, i16 2)
  %byte1 = load i8, ptr %data1
  %4 = zext i8 %byte1 to i16
  store i16 %4, ptr @"GI%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 2, ptr addrspace(1) addrspacecast (ptr @GG$ to ptr addrspace(1)), i16 0)
  %data = load ptr, ptr getelementptr (i8, ptr @GG$, i16 2)
  %byte = load i8, ptr %data
  %5 = zext i8 %byte to i16
  store i16 %5, ptr @"GG%", !tbaa !2
  %6 = load i16, ptr @"FILEI%", !tbaa !2
  %7 = add i16 %6, 2
  store i16 %7, ptr @"FILEI%", !tbaa !2
  br label %b4

b4:
  %sink = phi i16 [ %3, %b2 ], [ 1, %b3 ]
  store i16 %sink, ptr @"GGI%", !tbaa !2
  ret void
}

define cc 1000 void @LOADOBJECT(ptr dereferenceable(4) nonnull noundef %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  br label %1

1:
  %2 = phi i16 [ 0, %b1 ], [ %14, %13 ]
  %3 = mul nuw nsw i16 %2, 20
  %4 = add nuw nsw i16 %3, -24576
  store i16 %4, ptr @b$seg, !tbaa !2
  br label %5

5:
  %6 = phi i16 [ %math, %5 ], [ -320, %1 ]
  %7 = load i16, ptr @b$seg, !tbaa !2
  %8 = inttoptr i16 %7 to ptr addrspace(2)
  %9 = addrspacecast ptr addrspace(2) %8 to ptr addrspace(1)
  %10 = getelementptr i8, ptr addrspace(1) %9, i16 %6
  %11 = getelementptr i8, ptr addrspace(1) %10, i16 320
  store volatile i8 0, ptr addrspace(1) %11
  %12 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %6, i16 1)
  %math = extractvalue { i16, i1 } %12, 0
  %ov = extractvalue { i16, i1 } %12, 1
  br i1 %ov, label %13, label %5

13:
  %14 = add nuw nsw i16 %2, 1
  %exitcond1 = icmp eq i16 %14, 200
  br i1 %exitcond1, label %15, label %1

15:
  store i16 -24576, ptr @b$seg, !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr nonnull %0, i16 1, i16 -1, i16 32)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) addrspacecast (ptr @"NDTS%" to ptr addrspace(1)), i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) addrspacecast (ptr @"NLNS%" to ptr addrspace(1)), i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) addrspacecast (ptr @"NPLS%" to ptr addrspace(1)), i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string226, ptr nonnull %0)
  %16 = load i16, ptr @"NDTS%", !tbaa !2
  %17 = add i16 %16, -1
  %18 = icmp slt i16 %17, 0
  br i1 %18, label %b6, label %19

19:
  %20 = addrspacecast ptr %0 to ptr addrspace(1)
  br label %b5

b5:
  %21 = phi i16 [ %43, %b5 ], [ 0, %19 ]
  %22 = phi i16 [ %42, %b5 ], [ %16, %19 ]
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %20, i16 0)
  %23 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %24 = inttoptr i16 %23 to ptr addrspace(2), !llrm.descriptor !96
  %25 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %26 = getelementptr i8, ptr addrspace(1) %25, i16 %21
  %27 = getelementptr inbounds i8, ptr %0, i16 2
  %data2 = load ptr, ptr %27
  %byte2 = load i8, ptr %data2
  %28 = zext i8 %byte2 to i16
  %29 = add nsw i16 %28, -128
  store i16 %29, ptr addrspace(1) %26, !tbaa !20
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %20, i16 0)
  %30 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %31 = inttoptr i16 %30 to ptr addrspace(2), !llrm.descriptor !96
  %32 = addrspacecast ptr addrspace(2) %31 to ptr addrspace(1)
  %33 = getelementptr i8, ptr addrspace(1) %32, i16 %21
  %data1 = load ptr, ptr %27
  %byte1 = load i8, ptr %data1
  %34 = zext i8 %byte1 to i16
  %35 = add nsw i16 %34, -128
  store i16 %35, ptr addrspace(1) %33, !tbaa !24
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %20, i16 0)
  %36 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %37 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !96
  %38 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 %21
  %data = load ptr, ptr %27
  %byte = load i8, ptr %data
  %40 = zext i8 %byte to i16
  %41 = add nsw i16 %40, -128
  store i16 %41, ptr addrspace(1) %39, !tbaa !22
  %42 = add i16 %22, -1
  %43 = add i16 %21, 2
  %exitcond2 = icmp eq i16 %42, 0
  br i1 %exitcond2, label %b6, label %b5

b6:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 1, i16 1)
  ret void
}

define cc 1000 void @LOADQBINSIDE() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %0 = alloca [4 x i8]
  %1 = alloca [4 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull %0, i8 0, i16 4, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %1, i8 0, i16 4, i1 false)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string227, ptr nonnull %1)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string228, ptr nonnull %0)
  call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr nonnull %1, i16 1, i16 -1, i16 32)
  call void @llrm.ia16.out.i8(i16 968, i8 -128) memory(inaccessiblemem: readwrite)
  %2 = addrspacecast ptr %0 to ptr addrspace(1)
  br label %b5

b5:
  %3 = phi i16 [ %5, %b5 ], [ 384, %b1 ]
  call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %2, i16 0)
  %4 = getelementptr inbounds i8, ptr %0, i16 2
  %data1 = load ptr, ptr %4
  %byte1 = load i8, ptr %data1
  call void @llrm.ia16.out.i8(i16 969, i8 %byte1) memory(inaccessiblemem: readwrite)
  %5 = add nsw i16 %3, -1
  %exitcond = icmp eq i16 %5, 0
  br i1 %exitcond, label %6, label %b5

6:
  br label %7

7:
  %8 = phi i16 [ %15, %b16 ], [ 0, %6 ]
  %9 = phi i16 [ %17, %b16 ], [ 1, %6 ]
  %10 = add i16 %8, 99
  br label %b15

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 1, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %1)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %0)
  ret void

b15:
  %11 = phi i16 [ %8, %7 ], [ %15, %b15 ]
  call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %2, i16 0)
  %12 = getelementptr inbounds i8, ptr %0, i16 2
  %data = load ptr, ptr %12
  %byte = load i8, ptr %data
  %13 = zext i8 %byte to i16
  %14 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %11
  store i16 %13, ptr %14, !tbaa !4
  %15 = add i16 %11, 1
  %16 = icmp eq i16 %11, %10
  br i1 %16, label %b16, label %b15

b16:
  %17 = add nuw nsw i16 %9, 1
  %exitcond2 = icmp eq i16 %17, 101
  br i1 %exitcond2, label %b11, label %7
}

define cc 1000 void @LOADRECORD() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %0 = load i16, ptr @"GGI%", !tbaa !2
  %1 = load i16, ptr @"GI%", !tbaa !2
  %2 = icmp slt i16 %0, %1
  br i1 %2, label %b2, label %b3

b2:
  %3 = add nsw i16 %0, 1
  %4 = load i16, ptr @"GG%", !tbaa !2
  br label %b4

b3:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 2, ptr addrspace(1) addrspacecast (ptr @GI$ to ptr addrspace(1)), i16 0)
  %data1 = load ptr, ptr getelementptr (i8, ptr @GI$, i16 2)
  %byte1 = load i8, ptr %data1
  %5 = zext i8 %byte1 to i16
  store i16 %5, ptr @"GI%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 2, ptr addrspace(1) addrspacecast (ptr @GG$ to ptr addrspace(1)), i16 0)
  %data = load ptr, ptr getelementptr (i8, ptr @GG$, i16 2)
  %byte = load i8, ptr %data
  %6 = zext i8 %byte to i16
  %7 = load i16, ptr @"FILEI%", !tbaa !2
  %8 = add i16 %7, 2
  store i16 %8, ptr @"FILEI%", !tbaa !2
  br label %b4

b4:
  %9 = phi i16 [ %4, %b2 ], [ %6, %b3 ]
  %sink = phi i16 [ %3, %b2 ], [ 1, %b3 ]
  store i16 %sink, ptr @"GGI%", !tbaa !2
  br label %b14

b9:
  store i16 %9, ptr @"GG%", !tbaa !2
  %10 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KA%", i16 2), !tbaa !4
  store i16 %10, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 150), !tbaa !4
  %11 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KA%", i16 4), !tbaa !4
  store i16 %11, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 154), !tbaa !4
  %12 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KA%", i16 6), !tbaa !4
  store i16 %12, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 144), !tbaa !4
  %13 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KA%", i16 8), !tbaa !4
  store i16 %13, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 160), !tbaa !4
  ret void

b14:
  %14 = phi i16 [ 3, %b4 ], [ %27, %b14 ]
  %15 = phi i16 [ 8, %b4 ], [ %26, %b14 ]
  %16 = phi i16 [ %9, %b4 ], [ %24, %b14 ]
  %17 = tail call float @llvm.ldexp.f32.i16(float 1.000000e+00, i16 %14)
  %18 = sitofp i16 %16 to float
  %19 = fsub float %18, %17
  %20 = fcmp ult float %19, 0.000000e+00
  %21 = tail call i16 @llvm.lrint.i16.f32(float %19)
  %22 = xor i1 %20, true
  %23 = zext i1 %22 to i16
  %24 = select i1 %20, i16 %16, i16 %21
  %25 = getelementptr i8, ptr @"KA%", i16 %15
  store i16 %23, ptr %25, !tbaa !4
  %26 = add nsw i16 %15, -2
  %27 = add nsw i16 %14, -1
  %exitcond = icmp eq i16 %26, 0
  br i1 %exitcond, label %b9, label %b14
}

define cc 1000 void @MOV3DPOS(ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0, ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %1, ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %2) addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %3 = load i16, ptr @"NDTS%", !tbaa !2
  %4 = add i16 %3, -1
  %5 = icmp slt i16 %4, 0
  br i1 %5, label %b6, label %6

6:
  %7 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"X!", i16 2), !tbaa !2
  %8 = inttoptr i16 %7 to ptr addrspace(2), !llrm.descriptor !97
  %9 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Y!", i16 2), !tbaa !2
  %10 = inttoptr i16 %9 to ptr addrspace(2), !llrm.descriptor !97
  %11 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Z!", i16 2), !tbaa !2
  %12 = inttoptr i16 %11 to ptr addrspace(2), !llrm.descriptor !97
  br label %b5

b5:
  %13 = phi i16 [ %34, %b5 ], [ 0, %6 ]
  %14 = phi i16 [ %33, %b5 ], [ %3, %6 ]
  %15 = addrspacecast ptr addrspace(2) %12 to ptr addrspace(1)
  %16 = addrspacecast ptr addrspace(2) %10 to ptr addrspace(1)
  %17 = addrspacecast ptr addrspace(2) %8 to ptr addrspace(1)
  %18 = getelementptr i8, ptr addrspace(1) %17, i16 %13
  %19 = load float, ptr addrspace(1) %18, !tbaa !58
  %20 = load float, ptr %0
  %21 = fadd float %19, %20
  %22 = fpround float %21 to float
  store float %22, ptr addrspace(1) %18, !tbaa !58
  %23 = getelementptr i8, ptr addrspace(1) %16, i16 %13
  %24 = load float, ptr addrspace(1) %23, !tbaa !62
  %25 = load float, ptr %1
  %26 = fadd float %24, %25
  %27 = fpround float %26 to float
  store float %27, ptr addrspace(1) %23, !tbaa !62
  %28 = getelementptr i8, ptr addrspace(1) %15, i16 %13
  %29 = load float, ptr addrspace(1) %28, !tbaa !60
  %30 = load float, ptr %2
  %31 = fadd float %29, %30
  %32 = fpround float %31 to float
  store float %32, ptr addrspace(1) %28, !tbaa !60
  %33 = add i16 %14, -1
  %34 = add i16 %13, 4
  %exitcond = icmp eq i16 %33, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @OUTPUT0() addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %0 = load i16, ptr @"MAP%", !tbaa !2
  switch i16 %0, label %b2 [
    i16 0, label %2
    i16 1, label %1
  ]

1:
  br label %b23

2:
  br label %b8

3:
  %4 = load i16, ptr @"PY%", !tbaa !2
  %5 = sdiv i16 %4, 16
  %6 = getelementptr inbounds [2 x i8], ptr @"MUL128%", i16 %5
  %7 = load i16, ptr %6, !tbaa !4
  %8 = load i16, ptr @"PX%", !tbaa !2
  %9 = sdiv i16 %8, 16
  %10 = getelementptr [2 x i8], ptr @"SP%", i16 %7
  %11 = getelementptr [2 x i8], ptr %10, i16 %9
  store i16 24, ptr %11, !tbaa !4
  br label %b2

b2:
  ret void

b8:
  %12 = phi i16 [ %39, %b14 ], [ %0, %2 ]
  %13 = phi i16 [ %40, %b14 ], [ %0, %2 ]
  %14 = add nuw nsw i16 %12, -24576
  store i16 %14, ptr @b$seg, !tbaa !2
  %15 = getelementptr inbounds nuw [2 x i8], ptr @"FS%", i16 %13
  br label %b13

b13:
  %16 = phi ptr [ %38, %b13 ], [ @"SC%", %b8 ]
  %17 = phi i16 [ %math, %b13 ], [ -320, %b8 ]
  %18 = shl nsw i16 %17, 1
  %19 = getelementptr i8, ptr @"SLA%", i16 %18
  %20 = getelementptr i8, ptr %19, i16 640
  %21 = load i16, ptr %20, !tbaa !4
  %22 = icmp sgt i16 %13, %21
  %23 = shl nsw i16 %17, 1
  %24 = getelementptr i8, ptr @"SLB%", i16 %23
  %25 = getelementptr i8, ptr %24, i16 640
  %26 = load i16, ptr %25, !tbaa !4
  %27 = icmp slt i16 %13, %26
  %28 = and i1 %22, %27
  %29 = select i1 %28, ptr %16, ptr %15
  %30 = load i16, ptr %29, !tbaa !4
  %31 = trunc i16 %30 to i8
  %32 = load i16, ptr @b$seg, !tbaa !2
  %33 = inttoptr i16 %32 to ptr addrspace(2)
  %34 = addrspacecast ptr addrspace(2) %33 to ptr addrspace(1)
  %35 = getelementptr i8, ptr addrspace(1) %34, i16 %17
  %36 = getelementptr i8, ptr addrspace(1) %35, i16 320
  store volatile i8 %31, ptr addrspace(1) %36
  %37 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %17, i16 1)
  %math = extractvalue { i16, i1 } %37, 0
  %ov = extractvalue { i16, i1 } %37, 1
  %38 = getelementptr i8, ptr %16, i16 2
  br i1 %ov, label %b14, label %b13

b14:
  %39 = add nuw nsw i16 %12, 20
  %40 = add nuw nsw i16 %13, 1
  %exitcond3 = icmp eq i16 %39, 4000
  br i1 %exitcond3, label %3, label %b8

b23:
  %41 = phi i16 [ %60, %b29 ], [ 0, %1 ]
  %42 = phi i16 [ %61, %b29 ], [ 0, %1 ]
  %43 = add nuw nsw i16 %41, -24576
  store i16 %43, ptr @b$seg, !tbaa !2
  %44 = getelementptr inbounds nuw [2 x i8], ptr @"FS%", i16 %42
  br label %b28

b28:
  %45 = phi ptr [ %79, %b35 ], [ @"SC%", %b23 ]
  %46 = phi i16 [ 0, %b23 ], [ %78, %b35 ]
  %47 = shl nuw nsw i16 %46, 1
  %48 = getelementptr i8, ptr @"SLA%", i16 %47
  %49 = load i16, ptr %48, !tbaa !4
  %50 = icmp sgt i16 %42, %49
  %51 = shl nuw nsw i16 %46, 1
  %52 = getelementptr i8, ptr @"SLB%", i16 %51
  %53 = load i16, ptr %52, !tbaa !4
  %54 = icmp slt i16 %42, %53
  %55 = and i1 %50, %54
  %56 = select i1 %55, ptr %45, ptr %44
  %57 = load i16, ptr %56, !tbaa !4
  %58 = or i16 %46, %42
  %59 = icmp samesign ugt i16 %58, 127
  br i1 %59, label %b35, label %b34

b29:
  %60 = add nuw nsw i16 %41, 20
  %61 = add nuw nsw i16 %42, 1
  %exitcond1 = icmp eq i16 %60, 4000
  br i1 %exitcond1, label %3, label %b23

b34:
  %62 = getelementptr inbounds [2 x i8], ptr @"DIV2%", i16 %57
  %63 = load i16, ptr %62, !tbaa !4
  %64 = mul i16 %42, 2
  %65 = getelementptr inbounds i8, ptr @"MUL128%", i16 %64
  %66 = load i16, ptr %65, !tbaa !4
  %67 = shl i16 %66, 1
  %68 = shl nuw nsw i16 %46, 1
  %69 = add i16 %67, %68
  %70 = getelementptr i8, ptr @"SP%", i16 %69
  %71 = load i16, ptr %70, !tbaa !4
  %72 = add i16 %71, %63
  br label %b35

b35:
  %sink19 = phi i16 [ %72, %b34 ], [ %57, %b28 ]
  %73 = trunc i16 %sink19 to i8
  %74 = load i16, ptr @b$seg, !tbaa !2
  %75 = inttoptr i16 %74 to ptr addrspace(2)
  %76 = addrspacecast ptr addrspace(2) %75 to ptr addrspace(1)
  %77 = getelementptr i8, ptr addrspace(1) %76, i16 %46
  store volatile i8 %73, ptr addrspace(1) %77
  %78 = add nuw nsw i16 %46, 1
  %79 = getelementptr i8, ptr %45, i16 2
  %exitcond = icmp eq i16 %78, 320
  br i1 %exitcond, label %b29, label %b28
}

define cc 1000 void @OUTPUT3D() addrspace(1) "llrm-fp-eval"="x87-extended" nounwind nofree norecurse {
b1:
  %0 = load i16, ptr @"OBJ%", !tbaa !2
  %1 = shl i16 %0, 1
  %2 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZPO%", i16 2), !tbaa !2
  %3 = inttoptr i16 %2 to ptr addrspace(2), !llrm.descriptor !98
  %4 = addrspacecast ptr addrspace(2) %3 to ptr addrspace(1)
  %5 = getelementptr i8, ptr addrspace(1) %4, i16 %1
  %6 = load i16, ptr addrspace(1) %5, !tbaa !18
  %7 = load i16, ptr @"FTYPE%", !tbaa !2
  %8 = icmp eq i16 %7, 0
  br i1 %8, label %b3, label %9

9:
  br label %18

b2:
  ret void

b3:
  %10 = load i16, ptr @"NDTS%", !tbaa !2
  %11 = add i16 %10, -1
  %12 = icmp slt i16 %11, 0
  br i1 %12, label %b2, label %13

13:
  %14 = sitofp i16 %6 to float
  %15 = fdiv float 8.000000e+01, %14
  %16 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XS%", i16 2), !tbaa !2
  %17 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YS%", i16 2), !tbaa !2
  br label %b8

18:
  %19 = phi i16 [ %31, %30 ], [ 0, %9 ]
  %20 = mul nuw nsw i16 %19, 20
  %21 = add nuw nsw i16 %20, -24576
  store i16 %21, ptr @b$seg, !tbaa !2
  br label %22

22:
  %23 = phi i16 [ %math, %22 ], [ -320, %18 ]
  %24 = load i16, ptr @b$seg, !tbaa !2
  %25 = inttoptr i16 %24 to ptr addrspace(2)
  %26 = addrspacecast ptr addrspace(2) %25 to ptr addrspace(1)
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %23
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 320
  store volatile i8 1, ptr addrspace(1) %28
  %29 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %23, i16 1)
  %math = extractvalue { i16, i1 } %29, 0
  %ov = extractvalue { i16, i1 } %29, 1
  br i1 %ov, label %30, label %22

30:
  %31 = add nuw nsw i16 %19, 1
  %exitcond1 = icmp eq i16 %31, 200
  br i1 %exitcond1, label %32, label %18

32:
  store i16 -24576, ptr @b$seg, !tbaa !2
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 63) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  ret void

b8:
  %33 = phi i16 [ %114, %b18 ], [ 8194, %13 ]
  %34 = phi i16 [ %113, %b18 ], [ %10, %13 ]
  %35 = phi i16 [ %17, %13 ], [ %111, %b18 ]
  %36 = phi i16 [ %16, %13 ], [ %112, %b18 ]
  %37 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !98
  %38 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %39 = getelementptr i8, ptr addrspace(1) %38, i16 %33
  %40 = load i16, ptr addrspace(1) %39, !tbaa !70
  %41 = add i16 %40, 160
  %42 = icmp ult i16 %41, 320
  %43 = inttoptr i16 %35 to ptr addrspace(2), !llrm.descriptor !98
  %44 = addrspacecast ptr addrspace(2) %43 to ptr addrspace(1)
  %45 = getelementptr i8, ptr addrspace(1) %44, i16 %33
  %46 = load i16, ptr addrspace(1) %45, !tbaa !72
  %47 = add i16 %46, 100
  %48 = icmp ult i16 %47, 200
  %49 = and i1 %42, %48
  br i1 %49, label %b10, label %b12

b10:
  %50 = shl nsw i16 %46, 2
  %51 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YPK&", i16 2), !tbaa !2
  %52 = inttoptr i16 %51 to ptr addrspace(2), !llrm.descriptor !98
  %53 = addrspacecast ptr addrspace(2) %52 to ptr addrspace(1)
  %54 = getelementptr i8, ptr addrspace(1) %53, i16 %50
  %55 = getelementptr i8, ptr addrspace(1) %54, i16 400
  %56 = load i32, ptr addrspace(1) %55, !tbaa !16
  %57 = trunc i32 %56 to i16
  %58 = load i16, ptr @b$seg, !tbaa !2
  %59 = inttoptr i16 %58 to ptr addrspace(2)
  %60 = addrspacecast ptr addrspace(2) %59 to ptr addrspace(1)
  %61 = getelementptr i8, ptr addrspace(1) %60, i16 %41
  %62 = getelementptr i8, ptr addrspace(1) %61, i16 %57
  store volatile i8 0, ptr addrspace(1) %62
  %63 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XS%", i16 2), !tbaa !2
  %64 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YS%", i16 2), !tbaa !2
  %65 = inttoptr i16 %63 to ptr addrspace(2), !llrm.descriptor !98
  %66 = addrspacecast ptr addrspace(2) %65 to ptr addrspace(1)
  %67 = inttoptr i16 %64 to ptr addrspace(2), !llrm.descriptor !98
  %68 = addrspacecast ptr addrspace(2) %67 to ptr addrspace(1)
  br label %b12

b12:
  %69 = phi ptr addrspace(1) [ %44, %b8 ], [ %68, %b10 ]
  %70 = phi ptr addrspace(1) [ %38, %b8 ], [ %66, %b10 ]
  %71 = phi i16 [ %35, %b8 ], [ %64, %b10 ]
  %72 = phi i16 [ %36, %b8 ], [ %63, %b10 ]
  %73 = getelementptr i8, ptr addrspace(1) %70, i16 %33
  %74 = getelementptr i8, ptr addrspace(1) %73, i16 -8194
  %75 = load i16, ptr addrspace(1) %74, !tbaa !70
  %76 = add i16 %75, 160
  %77 = icmp ult i16 %76, 320
  %78 = getelementptr i8, ptr addrspace(1) %69, i16 %33
  %79 = getelementptr i8, ptr addrspace(1) %78, i16 -8194
  %80 = load i16, ptr addrspace(1) %79, !tbaa !72
  %81 = add i16 %80, 100
  %82 = icmp ult i16 %81, 200
  %83 = and i1 %77, %82
  br i1 %83, label %b16, label %b18

b16:
  %84 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Z!", i16 2), !tbaa !2
  %85 = inttoptr i16 %84 to ptr addrspace(2), !llrm.descriptor !98
  %86 = addrspacecast ptr addrspace(2) %85 to ptr addrspace(1)
  %87 = shl i16 %33, 1
  %88 = getelementptr i8, ptr addrspace(1) %86, i16 %87
  %89 = getelementptr i8, ptr addrspace(1) %88, i16 -16388
  %90 = load float, ptr addrspace(1) %89, !tbaa !60
  %91 = fmul float %15, %90
  %92 = fsub float 2.560000e+02, %91
  %93 = tail call i16 @llvm.lrint.i16.f32(float %92)
  %94 = tail call i16 @llvm.smax.i16(i16 %93, i16 80)
  %95 = shl nsw i16 %80, 2
  %96 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YPK&", i16 2), !tbaa !2
  %97 = inttoptr i16 %96 to ptr addrspace(2), !llrm.descriptor !98
  %98 = addrspacecast ptr addrspace(2) %97 to ptr addrspace(1)
  %99 = getelementptr i8, ptr addrspace(1) %98, i16 %95
  %100 = getelementptr i8, ptr addrspace(1) %99, i16 400
  %101 = load i32, ptr addrspace(1) %100, !tbaa !16
  %102 = trunc i32 %101 to i16
  %103 = trunc i16 %94 to i8
  %104 = load i16, ptr @b$seg, !tbaa !2
  %105 = inttoptr i16 %104 to ptr addrspace(2)
  %106 = addrspacecast ptr addrspace(2) %105 to ptr addrspace(1)
  %107 = getelementptr i8, ptr addrspace(1) %106, i16 %76
  %108 = getelementptr i8, ptr addrspace(1) %107, i16 %102
  store volatile i8 %103, ptr addrspace(1) %108
  %109 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XS%", i16 2), !tbaa !2
  %110 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YS%", i16 2), !tbaa !2
  br label %b18

b18:
  %111 = phi i16 [ %71, %b12 ], [ %110, %b16 ]
  %112 = phi i16 [ %72, %b12 ], [ %109, %b16 ]
  %113 = add i16 %34, -1
  %114 = add i16 %33, 2
  %exitcond2 = icmp eq i16 %113, 0
  br i1 %exitcond2, label %b2, label %b8
}

define cc 1000 void @PLASMABLOBS() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %0 = alloca [18 x i8]
  call void @llvm.memset.p0.i16(ptr align 2 %0, i8 0, i16 18, i1 false)
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  br label %b8

b2:
  %1 = phi i16 [ %263, %b184 ], [ %317, %b186 ], [ %317, %b193 ]
  %2 = icmp eq i16 %283, 0
  br i1 %2, label %b3, label %375

b3:
  %3 = phi i16 [ %310, %b2 ], [ %378, %b205 ]
  %4 = shl i16 %spec.store.select4, 1
  br label %b210

b4:
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %0)
  ret void

b8:
  %5 = phi i16 [ %6, %b8 ], [ 128, %b1 ]
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %6 = add nsw i16 %5, -1
  %exitcond = icmp eq i16 %6, 0
  br i1 %exitcond, label %7, label %b8

7:
  br label %b13

b13:
  %8 = phi i16 [ 0, %7 ], [ %9, %b13 ]
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %tmp4 = trunc i16 %8 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp4) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %9 = add nuw nsw i16 %8, 2
  %exitcond1 = icmp eq i16 %9, 64
  br i1 %exitcond1, label %10, label %b13

10:
  br label %b18

b18:
  %11 = phi i16 [ 64, %10 ], [ %13, %b18 ]
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %12 = add i16 %11, -2
  %tmp3 = trunc i16 %12 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp3) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %13 = add nsw i16 %11, -2
  %exitcond2 = icmp eq i16 %13, 0
  br i1 %exitcond2, label %14, label %b18

14:
  br label %b23

b23:
  %15 = phi i16 [ 0, %14 ], [ %16, %b23 ]
  %tmp2 = trunc i16 %15 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp2) memory(inaccessiblemem: readwrite)
  %tmp1 = trunc i16 %15 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp1) memory(inaccessiblemem: readwrite)
  %tmp = trunc i16 %15 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp) memory(inaccessiblemem: readwrite)
  %16 = add nuw nsw i16 %15, 1
  %exitcond3 = icmp eq i16 %16, 64
  br i1 %exitcond3, label %b24, label %b23

b24:
  tail call cc 1000 addrspace(1) void @GETPAL()
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  br label %b28

b28:
  %17 = phi i16 [ %18, %b28 ], [ 256, %b24 ]
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %18 = add nsw i16 %17, -1
  %exitcond4 = icmp eq i16 %18, 0
  br i1 %exitcond4, label %19, label %b28

19:
  br label %b33

b33:
  %20 = phi i16 [ -1352, %19 ], [ %46, %b44 ]
  %21 = phi i16 [ %45, %b44 ], [ -157, %19 ]
  %22 = icmp sgt i16 %21, -1
  br i1 %22, label %b35, label %b42

b35:
  %23 = uitofp nneg i16 %21 to float
  %24 = fdiv float %23, 4.500000e+01
  %25 = tail call float @llvm.fabs.f32(float %24)
  %26 = fcmp ogt float %25, 0x41E0000000000000
  br i1 %26, label %b38, label %b39, !prof !83

b37:
  %27 = tail call float @llvm.sin.f32(float %38)
  %28 = fmul float %27, 1.270000e+02
  %29 = tail call i16 @llvm.lrint.i16.f32(float %28)
  %30 = getelementptr i8, ptr @"FSIN2%", i16 %20
  %31 = getelementptr i8, ptr %30, i16 2318
  store i16 %29, ptr %31, !tbaa !4
  %32 = icmp samesign ult i16 %21, 476
  br i1 %32, label %b42, label %b44

b38:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b39:
  %33 = tail call float @llvm.sin.f32(float %24)
  %34 = fmul float %33, 6.300000e+01
  %35 = tail call i16 @llvm.lrint.i16.f32(float %34)
  %36 = getelementptr i8, ptr @"FSIN1%", i16 %20
  %37 = getelementptr i8, ptr %36, i16 1134
  store i16 %35, ptr %37, !tbaa !4
  %38 = fdiv float %23, 3.500000e+01
  %39 = tail call float @llvm.fabs.f32(float %38)
  %40 = fcmp ogt float %39, 0x41E0000000000000
  br i1 %40, label %b40, label %b37, !prof !83

b40:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b42:
  %41 = sitofp i16 %21 to float
  %42 = fdiv float %41, 2.500000e+01
  %43 = tail call float @llvm.fabs.f32(float %42)
  %44 = fcmp ogt float %43, 0x41E0000000000000
  br i1 %44, label %b45, label %b46, !prof !83

b44:
  %45 = add nsw i16 %21, 1
  %46 = add nsw i16 %20, 2
  %exitcond5 = icmp eq i16 %46, 0
  br i1 %exitcond5, label %47, label %b33

47:
  br label %b50

b45:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b46:
  %48 = tail call float @llvm.sin.f32(float %42)
  %49 = fmul float %48, 3.100000e+01
  %50 = tail call i16 @llvm.lrint.i16.f32(float %49)
  %51 = getelementptr i8, ptr @"FSIN3%", i16 %20
  %52 = getelementptr i8, ptr %51, i16 2318
  store i16 %50, ptr %52, !tbaa !4
  br label %b44

b50:
  %53 = phi i16 [ 64, %47 ], [ %71, %b50 ]
  %54 = phi i16 [ 312, %47 ], [ %70, %b50 ]
  %55 = phi i16 [ %69, %b50 ], [ -1, %47 ]
  %56 = phi i16 [ %spec.store.select1, %b50 ], [ -1, %47 ]
  %57 = and i16 %53, -64
  %58 = add i16 %55, %57
  %59 = sub i16 %53, %57
  %60 = getelementptr i8, ptr @"DT100%", i16 %54
  %61 = getelementptr i8, ptr %60, i16 46
  %62 = icmp eq i16 %56, 1
  %63 = select i1 %62, i16 %58, i16 %59
  store i16 %63, ptr %61, !tbaa !4
  %64 = icmp eq i16 %63, 0
  %65 = and i1 %62, %64
  %spec.store.select = select i1 %65, i16 -1, i16 %56
  %66 = icmp eq i16 %63, 63
  %67 = icmp eq i16 %spec.store.select, -1
  %68 = and i1 %66, %67
  %spec.store.select1 = select i1 %68, i16 1, i16 %spec.store.select
  %69 = add nsw i16 %55, -1
  %70 = add nsw i16 %54, -2
  %71 = add nuw nsw i16 %53, 1
  %exitcond6 = icmp eq i16 %70, 0
  br i1 %exitcond6, label %72, label %b50

72:
  br label %b64

b64:
  %73 = phi i16 [ -314, %72 ], [ %89, %b64 ]
  %74 = phi i16 [ %88, %b64 ], [ 0, %72 ]
  %75 = phi i16 [ %spec.store.select3, %b64 ], [ 1, %72 ]
  %76 = and i16 %74, 63
  %77 = getelementptr i8, ptr @"DT100%", i16 %73
  %78 = getelementptr i8, ptr %77, i16 674
  %79 = icmp eq i16 %75, -1
  %80 = xor i16 %76, 63
  %81 = select i1 %79, i16 %80, i16 %76
  store i16 %81, ptr %78, !tbaa !4
  %82 = icmp eq i16 %81, 63
  %83 = icmp eq i16 %75, 1
  %84 = and i1 %83, %82
  %spec.store.select2 = select i1 %84, i16 -1, i16 %75
  %85 = icmp eq i16 %81, 0
  %86 = icmp eq i16 %spec.store.select2, -1
  %87 = and i1 %85, %86
  %spec.store.select3 = select i1 %87, i16 1, i16 %spec.store.select2
  %88 = add nuw nsw i16 %74, 1
  %89 = add nsw i16 %73, 2
  %exitcond7 = icmp eq i16 %89, 0
  br i1 %exitcond7, label %b65, label %b64

b65:
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 4095, i16 2, i16 257, ptr nonnull %0)
  %90 = getelementptr inbounds i8, ptr %0, i16 2
  %91 = load i16, ptr %90, !tbaa !2
  %92 = inttoptr i16 %91 to ptr addrspace(2), !llrm.descriptor !99
  br label %93

93:
  %IV.S.1 = phi float [ 0.000000e+00, %b65 ], [ %IV.S.next.1, %b84 ]
  %94 = phi i16 [ 0, %b65 ], [ %109, %b84 ]
  %95 = phi i16 [ 0, %b65 ], [ %107, %b84 ]
  br label %b83

96:
  %97 = tail call i32 @llvm.lrint.i32.f32(float 0x3FF4CCCCC0000000)
  %98 = sitofp i32 %97 to float
  br label %110

b83:
  %99 = phi i16 [ %95, %93 ], [ %107, %b83 ]
  %IV.S. = phi float [ 0.000000e+00, %93 ], [ %IV.S.next., %b83 ]
  %100 = phi i16 [ 0, %93 ], [ %108, %b83 ]
  %101 = addrspacecast ptr addrspace(2) %92 to ptr addrspace(1)
  %102 = shl i16 %99, 1
  %103 = getelementptr i8, ptr addrspace(1) %101, i16 %102
  %104 = fdiv float %IV.S., 6.300000e+01
  %105 = fmul float %104, %IV.S.1
  %106 = call i16 @llvm.lrint.i16.f32(float %105)
  store i16 %106, ptr addrspace(1) %103, !tbaa !74
  %107 = add i16 %99, 1
  %IV.S.next. = fadd float %IV.S., 1.000000e+00
  %108 = add nuw nsw i16 %100, 1
  %exitcond8 = icmp eq i16 %108, 64
  br i1 %exitcond8, label %b84, label %b83

b84:
  %IV.S.next.1 = fadd float %IV.S.1, 1.000000e+00
  %109 = add nuw nsw i16 %94, 1
  %exitcond9 = icmp eq i16 %109, 64
  br i1 %exitcond9, label %96, label %93

110:
  %111 = phi i16 [ 0, %96 ], [ %155, %b94 ]
  %112 = phi i16 [ 0, %96 ], [ %120, %b94 ]
  %113 = sub nuw nsw i16 99, %112
  %114 = mul nuw nsw i16 %113, %113
  br label %b93

b93:
  %115 = phi i16 [ %111, %110 ], [ %155, %b117 ]
  %116 = phi i16 [ 0, %110 ], [ %156, %b117 ]
  %117 = icmp eq i16 %112, 99
  %118 = icmp eq i16 %116, 159
  %119 = and i1 %117, %118
  br i1 %119, label %b94.thread, label %b96

b94:
  %120 = add nuw nsw i16 %112, 1
  %exitcond11 = icmp eq i16 %120, 100
  br i1 %exitcond11, label %122, label %110

b94.thread:
  %121 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %115
  store i16 255, ptr %121, !tbaa !4
  br label %122

122:
  br label %b121

b96:
  %123 = sub nuw nsw i16 159, %116
  %124 = mul nuw nsw i16 %123, %123
  %125 = add nuw i16 %114, %124
  %126 = uitofp i16 %125 to float
  %127 = call float @llvm.sqrt.f32(float %126)
  %128 = fpround float %127 to float
  %129 = fcmp ogt float %128, 0.000000e+00
  br i1 %129, label %b98, label %b99

b97:
  %130 = sdiv i32 16384, %144
  %131 = trunc nsw i32 %130 to i16
  %132 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %115
  store i16 %131, ptr %132, !tbaa !4
  %133 = icmp sgt i32 %130, 255
  br i1 %133, label %b115, label %b117

b98:
  %134 = call float @llvm.log2.f32(float %128)
  %135 = fmul float %134, 0x3FF4CCCCC0000000
  %136 = fcmp ult float %135, 3.276750e+04
  br i1 %136, label %b108, label %b107, !prof !111

b99:
  %137 = fcmp oeq float %128, 0.000000e+00
  br i1 %137, label %b106, label %b102

b102:
  %138 = fcmp oeq float %98, 0x3FF4CCCCC0000000
  br i1 %138, label %b103, label %b105, !prof !84

b103:
  %139 = fneg float %128
  %140 = call float @llvm.log2.f32(float %139)
  %141 = fmul float %140, 0x3FF4CCCCC0000000
  %142 = fcmp ult float %141, 3.276750e+04
  br i1 %142, label %b112, label %b111, !prof !110

b105:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b106:
  %143 = phi float [ %147, %b108 ], [ %153, %b112 ], [ 0.000000e+00, %b99 ]
  %144 = call i32 @llvm.lrint.i32.f32(float %143)
  %145 = icmp eq i32 %144, 0
  br i1 %145, label %b113, label %b97, !prof !83

b107:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b108:
  %146 = call float @llvm.exp2.f32(float %135)
  %147 = fpround float %146 to float
  br label %b106

b111:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b112:
  %148 = and i32 %97, 1
  %149 = icmp eq i32 %148, 0
  %150 = call float @llvm.exp2.f32(float %141)
  %151 = fpround float %150 to float
  %152 = fneg float %151
  %153 = select i1 %149, float %151, float %152
  br label %b106

b113:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b115:
  %154 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %115
  store i16 255, ptr %154, !tbaa !4
  br label %b117

b117:
  %155 = add i16 %115, 1
  %156 = add nuw nsw i16 %116, 1
  %exitcond10 = icmp eq i16 %156, 160
  br i1 %exitcond10, label %b94, label %b93

b121:
  %157 = phi i16 [ 479, %122 ], [ %171, %b125 ]
  %158 = phi i16 [ -1280, %122 ], [ %170, %b125 ]
  %159 = phi i16 [ %169, %b125 ], [ -160, %122 ]
  %160 = ashr i16 %159, 15
  %161 = icmp sgt i16 %159, 319
  %162 = sext i1 %161 to i16
  %163 = or i16 %160, %162
  %164 = icmp eq i16 %163, 0
  br i1 %164, label %b124, label %b125

b124:
  %165 = icmp slt i16 %159, 160
  %166 = select i1 %165, i16 %159, i16 %157
  br label %b125

b125:
  %sink1 = phi i16 [ %166, %b124 ], [ 0, %b121 ]
  %167 = getelementptr i8, ptr @"FSIN4%", i16 %158
  %168 = getelementptr i8, ptr %167, i16 1598
  store i16 %sink1, ptr %168, !tbaa !4
  %169 = add nsw i16 %159, 1
  %170 = add nsw i16 %158, 2
  %171 = add nsw i16 %157, -1
  %exitcond12 = icmp eq i16 %170, 0
  br i1 %exitcond12, label %172, label %b121

172:
  br label %b132

b132:
  %173 = phi i16 [ 299, %172 ], [ %189, %b136 ]
  %174 = phi i16 [ -802, %172 ], [ %188, %b136 ]
  %175 = phi i16 [ %187, %b136 ], [ -100, %172 ]
  %176 = ashr i16 %175, 15
  %177 = icmp sgt i16 %175, 199
  %178 = sext i1 %177 to i16
  %179 = or i16 %176, %178
  %180 = icmp eq i16 %179, 0
  br i1 %180, label %b135, label %b136

b135:
  %181 = icmp sgt i16 %175, 99
  %182 = select i1 %181, i16 %173, i16 %175
  %183 = mul i16 %182, 160
  br label %b136

b136:
  %184 = phi i16 [ 0, %b132 ], [ %183, %b135 ]
  %185 = getelementptr i8, ptr @"CY%", i16 %174
  %186 = getelementptr i8, ptr %185, i16 802
  store i16 %184, ptr %186, !tbaa !4
  %187 = add nsw i16 %175, 1
  %188 = add nsw i16 %174, 2
  %189 = add nsw i16 %173, -1
  %exitcond13 = icmp eq i16 %188, 0
  br i1 %exitcond13, label %190, label %b132

190:
  br label %b143

b143:
  %191 = phi i16 [ -1536, %190 ], [ %197, %b143 ]
  %192 = phi i16 [ %196, %b143 ], [ 0, %190 ]
  %193 = call i16 @llvm.umin.i16(i16 %192, i16 255)
  %194 = getelementptr i8, ptr @"CD%", i16 %191
  %195 = getelementptr i8, ptr %194, i16 1536
  store i16 %193, ptr %195, !tbaa !4
  %196 = add nuw nsw i16 %192, 1
  %197 = add nsw i16 %191, 2
  %exitcond14 = icmp eq i16 %197, 0
  br i1 %exitcond14, label %198, label %b143

198:
  br label %b151

b151:
  %199 = phi i16 [ -12288, %198 ], [ %204, %b151 ]
  %200 = phi i16 [ -512, %198 ], [ %203, %b151 ]
  %201 = getelementptr i8, ptr @"DT%", i16 %200
  %202 = getelementptr i8, ptr %201, i16 512
  store i16 %199, ptr %202, !tbaa !4
  %203 = add nsw i16 %200, 2
  %204 = add nsw i16 %199, 64
  %exitcond15 = icmp eq i16 %203, 0
  br i1 %exitcond15, label %205, label %b151

205:
  br label %b156

b156:
  %206 = phi i16 [ -6, %205 ], [ %251, %b156 ]
  %207 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %208 = load float, ptr %207
  %209 = fmul float %208, 4.500000e+01
  %210 = fadd float %209, 4.500000e+01
  %211 = call float @llvm.rint.f32(float %210)
  %212 = fcmp olt float %210, %211
  %213 = sitofp i1 %212 to float
  %214 = fadd float %211, %213
  %215 = call i16 @llvm.lrint.i16.f32(float %214)
  %216 = getelementptr i8, ptr @"DSX%", i16 %206
  %217 = getelementptr i8, ptr %216, i16 8
  store i16 %215, ptr %217, !tbaa !4
  %218 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %219 = load float, ptr %218
  %220 = fmul float %219, 3.000000e+01
  %221 = fadd float %220, 3.000000e+01
  %222 = call float @llvm.rint.f32(float %221)
  %223 = fcmp olt float %221, %222
  %224 = sitofp i1 %223 to float
  %225 = fadd float %222, %224
  %226 = call i16 @llvm.lrint.i16.f32(float %225)
  %227 = getelementptr i8, ptr @"DSY%", i16 %206
  %228 = getelementptr i8, ptr %227, i16 8
  store i16 %226, ptr %228, !tbaa !4
  %229 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %230 = load float, ptr %229
  %231 = fmul float %230, 8.000000e+01
  %232 = fadd float %231, 8.000000e+01
  %233 = call float @llvm.rint.f32(float %232)
  %234 = fcmp olt float %232, %233
  %235 = sitofp i1 %234 to float
  %236 = fadd float %233, %235
  %237 = call i16 @llvm.lrint.i16.f32(float %236)
  %238 = getelementptr i8, ptr @"PSX%", i16 %206
  %239 = getelementptr i8, ptr %238, i16 8
  store i16 %237, ptr %239, !tbaa !4
  %240 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %241 = load float, ptr %240
  %242 = fmul float %241, 5.000000e+01
  %243 = fadd float %242, 5.000000e+01
  %244 = call float @llvm.rint.f32(float %243)
  %245 = fcmp olt float %243, %244
  %246 = sitofp i1 %245 to float
  %247 = fadd float %244, %246
  %248 = call i16 @llvm.lrint.i16.f32(float %247)
  %249 = getelementptr i8, ptr @"PSY%", i16 %206
  %250 = getelementptr i8, ptr %249, i16 8
  store i16 %248, ptr %250, !tbaa !4
  %251 = add nsw i16 %206, 2
  %exitcond16 = icmp eq i16 %251, 0
  br i1 %exitcond16, label %252, label %b156

252:
  %253 = getelementptr i8, ptr @"FSIN1%", i16 96
  br label %b159

b159:
  %254 = phi i16 [ 0, %252 ], [ %266, %b222 ], [ %266, %b211 ]
  %255 = phi i16 [ 0, %252 ], [ %315, %b222 ], [ %315, %b211 ]
  %256 = phi i16 [ 0, %252 ], [ %314, %b222 ], [ %314, %b211 ]
  %257 = phi i16 [ 0, %252 ], [ %313, %b222 ], [ %313, %b211 ]
  %258 = phi i16 [ 191, %252 ], [ %312, %b222 ], [ %312, %b211 ]
  %259 = phi i16 [ 128, %252 ], [ %311, %b222 ], [ %311, %b211 ]
  %260 = phi i16 [ 191, %252 ], [ %279, %b222 ], [ %279, %b211 ]
  %261 = phi i16 [ 128, %252 ], [ %280, %b222 ], [ %280, %b211 ]
  %262 = phi i16 [ 0, %252 ], [ %3, %b222 ], [ %3, %b211 ]
  %263 = phi i16 [ 0, %252 ], [ %1, %b222 ], [ %1, %b211 ]
  %264 = phi i16 [ 0, %252 ], [ %spec.store.select4, %b222 ], [ %spec.store.select4, %b211 ]
  %265 = phi i16 [ 0, %252 ], [ %283, %b222 ], [ %283, %b211 ]
  %266 = add nuw nsw i16 %254, 1
  %267 = add i16 %264, 2
  %268 = icmp sgt i16 %267, 156
  %spec.store.select4 = select i1 %268, i16 0, i16 %267
  %269 = uitofp nneg i16 %266 to float
  br label %b167

b167:
  %270 = phi i16 [ %309, %b172 ], [ -6, %b159 ]
  %271 = getelementptr i8, ptr @"DSX%", i16 %270
  %272 = getelementptr i8, ptr %271, i16 8
  %273 = load i16, ptr %272, !tbaa !4
  %274 = sitofp i16 %273 to float
  %275 = fdiv float %269, %274
  %276 = call float @llvm.fabs.f32(float %275)
  %277 = fcmp ogt float %276, 0x41E0000000000000
  br i1 %277, label %b169, label %b170, !prof !83

b168:
  %278 = icmp eq i16 %266, 51
  %279 = select i1 %278, i16 255, i16 %260
  %280 = select i1 %278, i16 192, i16 %261
  %281 = select i1 %278, i16 0, i16 %263
  %282 = icmp eq i16 %266, 151
  %283 = select i1 %282, i16 1, i16 %265
  switch i16 %266, label %b184 [
    i16 250, label %b181.thread
    i16 280, label %b4
  ]

b169:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b170:
  %284 = call float @llvm.sin.f32(float %275)
  %285 = getelementptr i8, ptr @"PSX%", i16 %270
  %286 = getelementptr i8, ptr %285, i16 8
  %287 = load i16, ptr %286, !tbaa !4
  %288 = sitofp i16 %287 to float
  %289 = fmul float %284, %288
  %290 = call i16 @llvm.lrint.i16.f32(float %289)
  %291 = getelementptr i8, ptr @"XP1%", i16 %270
  %292 = getelementptr i8, ptr %291, i16 8
  store i16 %290, ptr %292, !tbaa !4
  %293 = getelementptr i8, ptr @"DSY%", i16 %270
  %294 = getelementptr i8, ptr %293, i16 8
  %295 = load i16, ptr %294, !tbaa !4
  %296 = sitofp i16 %295 to float
  %297 = fdiv float %269, %296
  %298 = call float @llvm.fabs.f32(float %297)
  %299 = fcmp ogt float %298, 0x41E0000000000000
  br i1 %299, label %b171, label %b172, !prof !83

b171:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b172:
  %300 = call float @llvm.sin.f32(float %297)
  %301 = getelementptr i8, ptr @"PSY%", i16 %270
  %302 = getelementptr i8, ptr %301, i16 8
  %303 = load i16, ptr %302, !tbaa !4
  %304 = sitofp i16 %303 to float
  %305 = fmul float %300, %304
  %306 = call i16 @llvm.lrint.i16.f32(float %305)
  %307 = getelementptr i8, ptr @"YP1%", i16 %270
  %308 = getelementptr i8, ptr %307, i16 8
  store i16 %306, ptr %308, !tbaa !4
  %309 = add nsw i16 %270, 2
  %exitcond17 = icmp eq i16 %309, 0
  br i1 %exitcond17, label %b168, label %b167

b181.thread:
  call cc 1000 addrspace(1) void @GETPAL()
  br label %b184

b184:
  %310 = phi i16 [ 0, %b181.thread ], [ %262, %b168 ]
  %311 = phi i16 [ 0, %b181.thread ], [ %259, %b168 ]
  %312 = phi i16 [ 255, %b181.thread ], [ %258, %b168 ]
  %313 = phi i16 [ 63, %b181.thread ], [ %257, %b168 ]
  %314 = phi i16 [ 63, %b181.thread ], [ %256, %b168 ]
  %315 = phi i16 [ 63, %b181.thread ], [ %255, %b168 ]
  %316 = icmp slt i16 %281, 26
  br i1 %316, label %b186, label %b2

b186:
  %317 = add nsw i16 %281, 1
  %318 = icmp samesign ugt i16 %280, %279
  br i1 %318, label %b2, label %319

319:
  %320 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %321 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %322 = inttoptr i16 %320 to ptr addrspace(2), !llrm.descriptor !99
  %323 = addrspacecast ptr addrspace(2) %322 to ptr addrspace(1)
  %324 = sitofp i16 %317 to float
  %325 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %326 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %327 = inttoptr i16 %325 to ptr addrspace(2), !llrm.descriptor !99
  %328 = addrspacecast ptr addrspace(2) %327 to ptr addrspace(1)
  %329 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %330 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %331 = inttoptr i16 %329 to ptr addrspace(2), !llrm.descriptor !99
  %332 = addrspacecast ptr addrspace(2) %331 to ptr addrspace(1)
  %333 = add i16 %279, 1
  %334 = sub i16 %333, %280
  %335 = shl nuw nsw i16 %280, 1
  %336 = add i16 %330, %335
  %337 = getelementptr i8, ptr addrspace(1) %332, i16 %336
  %338 = add i16 %326, %335
  %339 = getelementptr i8, ptr addrspace(1) %328, i16 %338
  %340 = add i16 %321, %335
  %341 = getelementptr i8, ptr addrspace(1) %323, i16 %340
  %342 = trunc i16 %280 to i8
  br label %b193

b193:
  %343 = phi i8 [ %373, %b193 ], [ %342, %319 ]
  %344 = phi ptr addrspace(1) [ %372, %b193 ], [ %341, %319 ]
  %345 = phi ptr addrspace(1) [ %371, %b193 ], [ %339, %319 ]
  %346 = phi ptr addrspace(1) [ %370, %b193 ], [ %337, %319 ]
  %347 = phi i16 [ %369, %b193 ], [ %334, %319 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %343) memory(inaccessiblemem: readwrite)
  %348 = load i16, ptr addrspace(1) %344, !tbaa !64
  %349 = sitofp i16 %348 to float
  %350 = fdiv float %349, 2.600000e+01
  %351 = fmul float %350, %324
  %352 = fadd float %351, 0.000000e+00
  %353 = call i16 @llvm.lrint.i16.f32(float %352)
  %354 = trunc i16 %353 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %354) memory(inaccessiblemem: readwrite)
  %355 = load i16, ptr addrspace(1) %345, !tbaa !66
  %356 = sitofp i16 %355 to float
  %357 = fdiv float %356, 2.600000e+01
  %358 = fmul float %357, %324
  %359 = fadd float %358, 0.000000e+00
  %360 = call i16 @llvm.lrint.i16.f32(float %359)
  %361 = trunc i16 %360 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %361) memory(inaccessiblemem: readwrite)
  %362 = load i16, ptr addrspace(1) %346, !tbaa !68
  %363 = sitofp i16 %362 to float
  %364 = fdiv float %363, 2.600000e+01
  %365 = fmul float %364, %324
  %366 = fadd float %365, 0.000000e+00
  %367 = call i16 @llvm.lrint.i16.f32(float %366)
  %368 = trunc i16 %367 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %368) memory(inaccessiblemem: readwrite)
  %369 = add i16 %347, -1
  %370 = getelementptr i8, ptr addrspace(1) %346, i16 2
  %371 = getelementptr i8, ptr addrspace(1) %345, i16 2
  %372 = getelementptr i8, ptr addrspace(1) %344, i16 2
  %373 = add i8 %343, 1
  %374 = icmp eq i16 %369, 0
  br i1 %374, label %b2, label %b193

375:
  %376 = icmp slt i16 %310, 26
  %377 = zext i1 %376 to i16
  %378 = add nsw i16 %310, %377
  %379 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %380 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %381 = inttoptr i16 %379 to ptr addrspace(2), !llrm.descriptor !99
  %382 = addrspacecast ptr addrspace(2) %381 to ptr addrspace(1)
  %383 = sitofp i16 %378 to float
  %384 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %385 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %386 = inttoptr i16 %384 to ptr addrspace(2), !llrm.descriptor !99
  %387 = addrspacecast ptr addrspace(2) %386 to ptr addrspace(1)
  %388 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %389 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %390 = inttoptr i16 %388 to ptr addrspace(2), !llrm.descriptor !99
  %391 = addrspacecast ptr addrspace(2) %390 to ptr addrspace(1)
  %392 = add i16 %312, 1
  %393 = sub i16 %392, %311
  %394 = shl nuw nsw i16 %311, 1
  %395 = add i16 %389, %394
  %396 = getelementptr i8, ptr addrspace(1) %391, i16 %395
  %397 = add i16 %385, %394
  %398 = getelementptr i8, ptr addrspace(1) %387, i16 %397
  %399 = add i16 %380, %394
  %400 = getelementptr i8, ptr addrspace(1) %382, i16 %399
  %401 = trunc i16 %311 to i8
  br label %b205

b205:
  %402 = phi i8 [ %438, %b205 ], [ %401, %375 ]
  %403 = phi ptr addrspace(1) [ %437, %b205 ], [ %400, %375 ]
  %404 = phi ptr addrspace(1) [ %436, %b205 ], [ %398, %375 ]
  %405 = phi ptr addrspace(1) [ %435, %b205 ], [ %396, %375 ]
  %406 = phi i16 [ %434, %b205 ], [ %393, %375 ]
  call void @llrm.ia16.out.i8(i16 968, i8 %402) memory(inaccessiblemem: readwrite)
  %407 = load i16, ptr addrspace(1) %403, !tbaa !64
  %408 = sub i16 %313, %407
  %409 = sitofp i16 %408 to float
  %410 = fdiv float %409, 2.600000e+01
  %411 = fmul float %410, %383
  %412 = sitofp i16 %407 to float
  %413 = fadd float %411, %412
  %414 = call i16 @llvm.lrint.i16.f32(float %413)
  %415 = trunc i16 %414 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %415) memory(inaccessiblemem: readwrite)
  %416 = load i16, ptr addrspace(1) %404, !tbaa !66
  %417 = sub i16 %314, %416
  %418 = sitofp i16 %417 to float
  %419 = fdiv float %418, 2.600000e+01
  %420 = fmul float %419, %383
  %421 = sitofp i16 %416 to float
  %422 = fadd float %420, %421
  %423 = call i16 @llvm.lrint.i16.f32(float %422)
  %424 = trunc i16 %423 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %424) memory(inaccessiblemem: readwrite)
  %425 = load i16, ptr addrspace(1) %405, !tbaa !68
  %426 = sub i16 %315, %425
  %427 = sitofp i16 %426 to float
  %428 = fdiv float %427, 2.600000e+01
  %429 = fmul float %428, %383
  %430 = sitofp i16 %425 to float
  %431 = fadd float %429, %430
  %432 = call i16 @llvm.lrint.i16.f32(float %431)
  %433 = trunc i16 %432 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %433) memory(inaccessiblemem: readwrite)
  %434 = add i16 %406, -1
  %435 = getelementptr i8, ptr addrspace(1) %405, i16 2
  %436 = getelementptr i8, ptr addrspace(1) %404, i16 2
  %437 = getelementptr i8, ptr addrspace(1) %403, i16 2
  %438 = add i8 %402, 1
  %439 = icmp eq i16 %434, 0
  br i1 %439, label %b3, label %b205

b210:
  %440 = phi ptr [ %502, %b216 ], [ %253, %b3 ]
  %441 = phi i16 [ 0, %b3 ], [ %501, %b216 ]
  %442 = phi i16 [ 0, %b3 ], [ %500, %b216 ]
  %443 = add nuw nsw i16 %442, -24576
  store i16 %443, ptr @b$seg, !tbaa !2
  %444 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 2), !tbaa !4
  %445 = sub i16 %441, %444
  %446 = getelementptr [2 x i8], ptr @"CY%", i16 %445
  %447 = getelementptr i8, ptr %446, i16 200
  %448 = load i16, ptr %447, !tbaa !4
  store i16 %448, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 2), !tbaa !4
  %449 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 4), !tbaa !4
  %450 = sub i16 %441, %449
  %451 = getelementptr [2 x i8], ptr @"CY%", i16 %450
  %452 = getelementptr i8, ptr %451, i16 200
  %453 = load i16, ptr %452, !tbaa !4
  store i16 %453, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 4), !tbaa !4
  %454 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 6), !tbaa !4
  %455 = sub i16 %441, %454
  %456 = getelementptr [2 x i8], ptr @"CY%", i16 %455
  %457 = getelementptr i8, ptr %456, i16 200
  %458 = load i16, ptr %457, !tbaa !4
  store i16 %458, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 6), !tbaa !4
  %459 = sub i16 %441, %spec.store.select4
  br label %b215

b211:
  %460 = load i16, ptr @"XIT%", !tbaa !2
  switch i16 %460, label %b159 [
    i16 0, label %b220
    i16 1, label %b4
  ]

b215:
  %461 = phi i16 [ 0, %b210 ], [ %551, %b219 ]
  %462 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 2), !tbaa !4
  %463 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 2), !tbaa !4
  %464 = mul i16 %463, -2
  %465 = shl nuw nsw i16 %461, 1
  %466 = add i16 %464, %465
  %467 = getelementptr i8, ptr @"FSIN4%", i16 %466
  %468 = getelementptr i8, ptr %467, i16 638
  %469 = load i16, ptr %468, !tbaa !4
  %470 = getelementptr [2 x i8], ptr @"SP%", i16 %462
  %471 = getelementptr [2 x i8], ptr %470, i16 %469
  %472 = load i16, ptr %471, !tbaa !4
  %473 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 4), !tbaa !4
  %474 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 4), !tbaa !4
  %475 = mul i16 %474, -2
  %476 = shl nuw nsw i16 %461, 1
  %477 = add i16 %475, %476
  %478 = getelementptr i8, ptr @"FSIN4%", i16 %477
  %479 = getelementptr i8, ptr %478, i16 638
  %480 = load i16, ptr %479, !tbaa !4
  %481 = getelementptr [2 x i8], ptr @"SP%", i16 %473
  %482 = getelementptr [2 x i8], ptr %481, i16 %480
  %483 = load i16, ptr %482, !tbaa !4
  %484 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 6), !tbaa !4
  %485 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 6), !tbaa !4
  %486 = mul i16 %485, -2
  %487 = shl nuw nsw i16 %461, 1
  %488 = add i16 %486, %487
  %489 = getelementptr i8, ptr @"FSIN4%", i16 %488
  %490 = getelementptr i8, ptr %489, i16 638
  %491 = load i16, ptr %490, !tbaa !4
  %492 = getelementptr [2 x i8], ptr @"SP%", i16 %484
  %493 = getelementptr [2 x i8], ptr %492, i16 %491
  %494 = load i16, ptr %493, !tbaa !4
  %495 = getelementptr [2 x i8], ptr @"CD%", i16 %472
  %496 = getelementptr [2 x i8], ptr %495, i16 %483
  %497 = getelementptr [2 x i8], ptr %496, i16 %494
  %498 = load i16, ptr %497, !tbaa !4
  %499 = icmp slt i16 %498, 192
  br i1 %499, label %b217, label %b218

b216:
  %500 = add nuw nsw i16 %442, 20
  %501 = add nuw nsw i16 %441, 1
  %502 = getelementptr i8, ptr %440, i16 2
  %exitcond21 = icmp eq i16 %501, 200
  br i1 %exitcond21, label %b211, label %b210

b217:
  %503 = trunc i16 %498 to i8
  br label %b219

b218:
  %504 = shl nuw nsw i16 %461, 1
  %505 = getelementptr i8, ptr @"FSIN3%", i16 %4
  %506 = getelementptr i8, ptr %505, i16 %504
  %507 = getelementptr i8, ptr %506, i16 1280
  %508 = load i16, ptr %507, !tbaa !4
  %509 = mul i16 %441, 2
  %510 = getelementptr inbounds i8, ptr @"FSIN3%", i16 %509
  %511 = getelementptr inbounds i8, ptr %510, i16 1280
  %512 = load i16, ptr %511, !tbaa !4
  %513 = shl nuw nsw i16 %461, 1
  %514 = getelementptr i8, ptr %440, i16 %513
  %515 = load i16, ptr %514, !tbaa !4
  %516 = mul i16 %459, 2
  %517 = getelementptr i8, ptr @"FSIN3%", i16 %516
  %518 = getelementptr i8, ptr %517, i16 1280
  %519 = load i16, ptr %518, !tbaa !4
  %520 = shl nuw nsw i16 %461, 1
  %521 = getelementptr i8, ptr @"FSIN2%", i16 %520
  %522 = getelementptr i8, ptr %521, i16 1280
  %523 = load i16, ptr %522, !tbaa !4
  %524 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %519
  %525 = getelementptr [2 x i8], ptr %524, i16 %523
  %526 = getelementptr [2 x i8], ptr %525, i16 %spec.store.select4
  %527 = getelementptr i8, ptr %526, i16 1280
  %528 = load i16, ptr %527, !tbaa !4
  %529 = getelementptr [2 x i8], ptr @"DT100%", i16 %508
  %530 = getelementptr [2 x i8], ptr %529, i16 %512
  %531 = getelementptr [2 x i8], ptr %530, i16 %515
  %532 = getelementptr [2 x i8], ptr %531, i16 %528
  %533 = getelementptr i8, ptr %532, i16 360
  %534 = load i16, ptr %533, !tbaa !4
  %535 = getelementptr inbounds nuw [2 x i8], ptr @"DT%", i16 %498
  %536 = load i16, ptr %535, !tbaa !4
  %537 = add i16 %536, %534
  %538 = shl i16 %537, 1
  %539 = getelementptr inbounds i8, ptr %0, i16 2
  %540 = load i16, ptr %539, !tbaa !2
  %541 = inttoptr i16 %540 to ptr addrspace(2), !llrm.descriptor !99
  %542 = addrspacecast ptr addrspace(2) %541 to ptr addrspace(1)
  %543 = getelementptr i8, ptr addrspace(1) %542, i16 %538
  %544 = load i16, ptr addrspace(1) %543, !tbaa !74
  %545 = trunc i16 %544 to i8
  %546 = add i8 %545, -64
  br label %b219

b219:
  %sink4 = phi i8 [ %503, %b217 ], [ %546, %b218 ]
  %547 = load i16, ptr @b$seg, !tbaa !2
  %548 = inttoptr i16 %547 to ptr addrspace(2)
  %549 = addrspacecast ptr addrspace(2) %548 to ptr addrspace(1)
  %550 = getelementptr i8, ptr addrspace(1) %549, i16 %461
  store volatile i8 %sink4, ptr addrspace(1) %550
  %551 = add nuw nsw i16 %461, 1
  %exitcond20 = icmp eq i16 %551, 320
  br i1 %exitcond20, label %b216, label %b215

b220:
  %552 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %553 = icmp eq i8 %552, 1
  br i1 %553, label %b222.thread, label %b222

b222.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b4

b222:
  %554 = icmp eq i16 %460, 1
  br i1 %554, label %b4, label %b159
}

define cc 1000 void @PRECALCULATIONS() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %6, %b5 ], [ -512, %b1 ]
  %1 = phi i16 [ 0, %b1 ], [ %5, %b5 ]
  %2 = lshr i16 %1, 1
  %3 = getelementptr i8, ptr @"DIV2%", i16 %0
  %4 = getelementptr i8, ptr %3, i16 512
  store i16 %2, ptr %4, !tbaa !4
  %5 = add nuw nsw i16 %1, 1
  %6 = add nsw i16 %0, 2
  %exitcond = icmp eq i16 %6, 0
  br i1 %exitcond, label %7, label %b5

7:
  br label %b15

b15:
  %8 = phi i16 [ 0, %7 ], [ %13, %b15 ]
  %9 = phi i16 [ -66, %7 ], [ %12, %b15 ]
  %10 = getelementptr i8, ptr @"MUL32%", i16 %9
  %11 = getelementptr i8, ptr %10, i16 66
  store i16 %8, ptr %11, !tbaa !4
  %12 = add nsw i16 %9, 2
  %13 = add nuw nsw i16 %8, 32
  %exitcond2 = icmp eq i16 %12, 0
  br i1 %exitcond2, label %14, label %b15

14:
  br label %b20

b20:
  %15 = phi i16 [ 0, %14 ], [ %20, %b20 ]
  %16 = phi i16 [ -256, %14 ], [ %19, %b20 ]
  %17 = getelementptr i8, ptr @"MUL128%", i16 %16
  %18 = getelementptr i8, ptr %17, i16 256
  store i16 %15, ptr %18, !tbaa !4
  %19 = add nsw i16 %16, 2
  %20 = add nuw nsw i16 %15, 128
  %exitcond3 = icmp eq i16 %19, 0
  br i1 %exitcond3, label %21, label %b20

21:
  br label %22

22:
  %23 = phi i16 [ %35, %b31 ], [ 0, %21 ]
  %24 = phi i16 [ %37, %b31 ], [ 0, %21 ]
  %25 = shl nuw nsw i16 %24, 3
  %26 = and i16 %25, 992
  %27 = getelementptr inbounds nuw [2 x i8], ptr @"CD%", i16 %26
  br label %b30

b30:
  %28 = phi i16 [ %23, %22 ], [ %35, %b30 ]
  %29 = phi i16 [ 0, %22 ], [ %36, %b30 ]
  %30 = lshr i16 %29, 2
  %31 = getelementptr inbounds nuw [2 x i8], ptr %27, i16 %30
  %32 = load i16, ptr %31, !tbaa !4
  %33 = shl i16 %32, 7
  %34 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %28
  store i16 %33, ptr %34, !tbaa !4
  %35 = add i16 %28, 1
  %36 = add nuw nsw i16 %29, 1
  %exitcond4 = icmp eq i16 %36, 128
  br i1 %exitcond4, label %b31, label %b30

b31:
  %37 = add nuw nsw i16 %24, 1
  %exitcond5 = icmp eq i16 %37, 128
  br i1 %exitcond5, label %38, label %22

38:
  %39 = getelementptr i8, ptr @"FS%", i16 200
  br label %b35

b35:
  %40 = phi ptr [ %39, %38 ], [ %61, %b41 ]
  %41 = phi i16 [ 200, %38 ], [ %60, %b41 ]
  %42 = phi float [ %59, %b41 ], [ 0.000000e+00, %38 ]
  %43 = fcmp oeq float %42, 0.000000e+00
  %44 = select i1 %43, float 0x3F847AE140000000, float %42
  %45 = fdiv float %44, 0x404CA66660000000
  %46 = tail call float @llvm.fabs.f32(float %45)
  %47 = fcmp ogt float %46, 0x41E0000000000000
  br i1 %47, label %b40, label %b41, !prof !83

b36:
  ret void

b40:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b41:
  %48 = tail call float @llvm.sin.f32(float %45)
  %49 = fdiv float 2.400000e+01, %48
  %50 = fpround float %49 to float
  %51 = fsub float 2.550000e+02, %50
  %52 = fpround float %51 to float
  %53 = fcmp olt float %52, 0.000000e+00
  %54 = tail call i16 @llvm.lrint.i16.f32(float %52)
  %55 = select i1 %53, i16 0, i16 %54
  %56 = getelementptr i8, ptr @"FS%", i16 %41
  %57 = getelementptr i8, ptr %56, i16 -2
  store i16 %55, ptr %57, !tbaa !4
  store i16 %55, ptr %40, !tbaa !4
  %58 = fadd float %44, 0x3FD47AE140000000
  %59 = fpround float %58 to float
  %60 = add nsw i16 %41, -2
  %61 = getelementptr i8, ptr %40, i16 2
  %exitcond6 = icmp eq i16 %60, 0
  br i1 %exitcond6, label %b36, label %b35
}

define cc 1000 void @PREHISTORICODE() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %slot = alloca i8
  %view = alloca [4 x i8]
  %slot1 = alloca i8
  %view1 = alloca [4 x i8]
  %0 = alloca [4 x i8]
  call void @llvm.memset.p0.i16(ptr nonnull %0, i8 0, i16 4, i1 false)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 12, i16 2)
  br label %1

1:
  %2 = phi i16 [ %60, %b19 ], [ 0, %b1 ]
  %3 = phi i16 [ %61, %b19 ], [ 0, %b1 ]
  %4 = phi i16 [ %62, %b19 ], [ 0, %b1 ]
  %5 = phi i16 [ %63, %b19 ], [ 0, %b1 ]
  %6 = phi i16 [ %64, %b19 ], [ 15, %b1 ]
  %7 = add i16 %5, 1
  br label %b2

b2:
  %8 = phi i16 [ 1, %b12 ], [ %2, %1 ]
  %9 = phi i16 [ 1, %b12 ], [ %7, %1 ]
  %10 = phi i16 [ 0, %b12 ], [ %6, %1 ]
  %11 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %12 = icmp eq i8 %11, 1
  br i1 %12, label %16, label %13

13:
  %14 = load i16, ptr @"XIT%", !tbaa !2
  %15 = icmp eq i16 %14, 1
  br i1 %15, label %b3, label %b6

16:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b3

b3:
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %0)
  ret void

b6:
  call cc 1000 addrspace(1) void @llrm.qb.B$COLR(i16 1, i16 15, i16 2)
  call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 15, i16 1, i16 18, i16 4)
  store i8 34, ptr %slot1
  store i16 1, ptr %view1
  %17 = getelementptr inbounds i8, ptr %view1, i16 2
  store ptr %slot1, ptr %17
  %18 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string232, ptr nonnull %view1)
  %19 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %18, ptr @$string233)
  store i8 34, ptr %slot
  store i16 1, ptr %view
  %20 = getelementptr inbounds i8, ptr %view, i16 2
  store ptr %slot, ptr %20
  %21 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %19, ptr nonnull %view)
  %22 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %21, ptr @$string234)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr %22)
  %23 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %24 = load float, ptr %23
  %25 = fmul float %24, 6.300000e+01
  %26 = fadd float %25, 1.000000e+00
  %27 = call float @llvm.rint.f32(float %26)
  %28 = fcmp olt float %26, %27
  %29 = sitofp i1 %28 to float
  %30 = fadd float %27, %29
  %31 = call i16 @llvm.lrint.i16.f32(float %30)
  %32 = sitofp i16 %31 to float
  br label %b11

b11:
  %33 = phi i16 [ %38, %b11 ], [ 479, %b6 ]
  %IV.S. = phi float [ 1.000000e+00, %b6 ], [ %IV.S.next., %b11 ]
  %34 = phi i16 [ 1, %b6 ], [ %37, %b11 ]
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %34, i16 480)
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 640, i16 %33)
  %35 = fdiv float %IV.S., %32
  %36 = call i16 @llvm.lrint.i16.f32(float %35)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %36, i16 -1, i16 0)
  %IV.S.next. = fadd float %IV.S., 1.500000e+01
  %37 = add nuw nsw i16 %34, 15
  %38 = add nsw i16 %33, -15
  %exitcond = icmp eq i16 %38, -166
  br i1 %exitcond, label %b12, label %b11

b12:
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 %4, i16 %3)
  %39 = sitofp i16 %9 to float
  call cc 1000 addrspace(1) void @llrm.qb.B$CIRC(float %39, i16 %10)
  %40 = icmp eq i16 %9, 30
  br i1 %40, label %b2, label %b15

b15:
  %41 = icmp ne i16 %9, 29
  %42 = icmp eq i16 %8, 0
  %43 = select i1 %41, i1 true, i1 %42
  br i1 %43, label %b19, label %b17

b17:
  %44 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %45 = load float, ptr %44
  %46 = fmul float %45, 6.400000e+02
  %47 = call float @llvm.rint.f32(float %46)
  %48 = fcmp olt float %46, %47
  %49 = sitofp i1 %48 to float
  %50 = fadd float %47, %49
  %51 = call i16 @llvm.lrint.i16.f32(float %50)
  %52 = call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %53 = load float, ptr %52
  %54 = fmul float %53, 4.800000e+02
  %55 = call float @llvm.rint.f32(float %54)
  %56 = fcmp olt float %54, %55
  %57 = sitofp i1 %56 to float
  %58 = fadd float %55, %57
  %59 = call i16 @llvm.lrint.i16.f32(float %58)
  br label %b19

b19:
  %60 = phi i16 [ 0, %b17 ], [ %8, %b15 ]
  %61 = phi i16 [ %59, %b17 ], [ %3, %b15 ]
  %62 = phi i16 [ %51, %b17 ], [ %4, %b15 ]
  %63 = phi i16 [ 0, %b17 ], [ %9, %b15 ]
  %64 = phi i16 [ 15, %b17 ], [ %10, %b15 ]
  %65 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr %65, ptr nonnull %0)
  %66 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr nonnull %0, ptr @$string235)
  %67 = icmp eq i16 %66, 0
  br i1 %67, label %1, label %68

68:
  %69 = load i16, ptr @"XIT%", !tbaa !2
  %70 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %71 = icmp eq i8 %70, 1
  br i1 %71, label %16, label %76

72:
  %73 = phi i16 [ 2, %78 ], [ %84, %b31 ]
  %74 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %75 = icmp eq i8 %74, 1
  br i1 %75, label %16, label %b31

76:
  %77 = icmp eq i16 %69, 1
  br i1 %77, label %b3, label %78

78:
  %79 = tail call i16 @llvm.lrint.i16.f32(float 3.093750e+01)
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 320, i16 240)
  call cc 1000 addrspace(1) void @llrm.qb.B$CIRC(float 1.000000e+00, i16 %79)
  br label %72

b31:
  %80 = uitofp nneg i16 %73 to float
  %81 = fmul float %80, 6.250000e-02
  %82 = fsub float 3.100000e+01, %81
  %83 = call i16 @llvm.lrint.i16.f32(float %82)
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 320, i16 240)
  call cc 1000 addrspace(1) void @llrm.qb.B$CIRC(float %80, i16 %83)
  %84 = add nuw nsw i16 %73, 1
  %exitcond1 = icmp eq i16 %84, 481
  br i1 %exitcond1, label %85, label %72

85:
  br label %b41

b41:
  %86 = phi i16 [ %90, %b45 ], [ 1, %85 ]
  %87 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %88 = icmp eq i8 %87, 1
  br i1 %88, label %16, label %b45

b45:
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 320, i16 240)
  %89 = uitofp nneg i16 %86 to float
  call cc 1000 addrspace(1) void @llrm.qb.B$CIRC(float %89, i16 0)
  %90 = add nuw nsw i16 %86, 1
  %exitcond2 = icmp eq i16 %90, 641
  br i1 %exitcond2, label %b3, label %b41
}

define cc 1000 void @RGBLIGHTS() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  br label %b6

b2:
  ret void

b6:
  %0 = phi i16 [ 0, %b1 ], [ %1, %b6 ]
  %tmp = trunc i16 %0 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %tmp) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 0) memory(inaccessiblemem: readwrite)
  %1 = add nuw nsw i16 %0, 1
  %exitcond = icmp eq i16 %1, 128
  br i1 %exitcond, label %b7, label %b6

b7:
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %2 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R1%", i16 2), !tbaa !2
  %3 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R1%", i16 10), !tbaa !2
  %4 = inttoptr i16 %2 to ptr addrspace(2), !llrm.descriptor !100
  %5 = addrspacecast ptr addrspace(2) %4 to ptr addrspace(1)
  %6 = getelementptr i8, ptr addrspace(1) %5, i16 12
  %7 = getelementptr i8, ptr addrspace(1) %6, i16 %3
  br label %8

8:
  %9 = phi i16 [ 0, %b7 ], [ %30, %b17 ]
  %IV.S.2 = phi float [ 0.000000e+00, %b7 ], [ %IV.S.next.2, %b17 ]
  %10 = phi i16 [ 0, %b7 ], [ %22, %b17 ]
  %11 = fmul float %IV.S.2, 0x4029333340000000
  %12 = tail call i16 @llvm.lrint.i16.f32(float %11)
  %13 = trunc i16 %12 to i8
  br label %14

14:
  %15 = phi i16 [ %9, %8 ], [ %30, %b22 ]
  %IV.S.1 = phi float [ 0.000000e+00, %8 ], [ %IV.S.next.1, %b22 ]
  %16 = phi i16 [ 0, %8 ], [ %32, %b22 ]
  %17 = fmul float %IV.S.1, 0x4029333340000000
  %18 = tail call i16 @llvm.lrint.i16.f32(float %17)
  %19 = trunc i16 %18 to i8
  %20 = shl i16 %15, 1
  %21 = getelementptr i8, ptr addrspace(1) %7, i16 %20
  br label %b21

b17:
  %IV.S.next.2 = fadd float %IV.S.2, 1.000000e+00
  %22 = add nuw nsw i16 %10, 1
  %exitcond3 = icmp eq i16 %22, 6
  br i1 %exitcond3, label %23, label %8

23:
  br label %b26

b21:
  %24 = phi i16 [ %31, %b21 ], [ -12, %14 ]
  %25 = phi i16 [ %15, %14 ], [ %30, %b21 ]
  %IV.S. = phi float [ 0.000000e+00, %14 ], [ %IV.S.next., %b21 ]
  tail call void @llrm.ia16.out.i8(i16 969, i8 %13) memory(inaccessiblemem: readwrite)
  tail call void @llrm.ia16.out.i8(i16 969, i8 %19) memory(inaccessiblemem: readwrite)
  %26 = fmul float %IV.S., 0x4029333340000000
  %27 = tail call i16 @llvm.lrint.i16.f32(float %26)
  %28 = trunc i16 %27 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %28) memory(inaccessiblemem: readwrite)
  %29 = getelementptr i8, ptr addrspace(1) %21, i16 %24
  store i16 %25, ptr addrspace(1) %29, !tbaa !76
  %30 = add i16 %25, 1
  %IV.S.next. = fadd float %IV.S., 1.000000e+00
  %31 = add nsw i16 %24, 2
  %exitcond1 = icmp eq i16 %31, 0
  br i1 %exitcond1, label %b22, label %b21

b22:
  %IV.S.next.1 = fadd float %IV.S.1, 1.000000e+00
  %32 = add nuw nsw i16 %16, 1
  %exitcond2 = icmp eq i16 %32, 6
  br i1 %exitcond2, label %b17, label %14

33:
  %34 = tail call i32 @llvm.lrint.i32.f32(float 0x40019999A0000000)
  %35 = sitofp i32 %34 to float
  br label %46

b26:
  %36 = phi i16 [ 0, %23 ], [ %45, %b26 ]
  %37 = phi i16 [ 0, %23 ], [ %44, %b26 ]
  %38 = phi i16 [ -12, %23 ], [ %43, %b26 ]
  %39 = getelementptr i8, ptr @"EPI6%", i16 %38
  %40 = getelementptr i8, ptr %39, i16 12
  store i16 %36, ptr %40, !tbaa !4
  %41 = getelementptr i8, ptr @"EPI36%", i16 %38
  %42 = getelementptr i8, ptr %41, i16 12
  store i16 %37, ptr %42, !tbaa !4
  %43 = add nsw i16 %38, 2
  %44 = add nuw nsw i16 %37, 36
  %45 = add nuw nsw i16 %36, 6
  %exitcond4 = icmp eq i16 %43, 0
  br i1 %exitcond4, label %33, label %b26

46:
  %47 = phi i16 [ 0, %33 ], [ %91, %b37 ]
  %48 = phi i16 [ 0, %33 ], [ %56, %b37 ]
  %49 = sub nuw nsw i16 99, %48
  %50 = mul nuw nsw i16 %49, %49
  br label %b36

b36:
  %51 = phi i16 [ %47, %46 ], [ %91, %b60 ]
  %52 = phi i16 [ 0, %46 ], [ %92, %b60 ]
  %53 = icmp eq i16 %48, 99
  %54 = icmp eq i16 %52, 159
  %55 = and i1 %53, %54
  br i1 %55, label %b37.thread, label %b39

b37:
  %56 = add nuw nsw i16 %48, 1
  %exitcond6 = icmp eq i16 %56, 100
  br i1 %exitcond6, label %58, label %46

b37.thread:
  %57 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %51
  store i16 255, ptr %57, !tbaa !4
  br label %58

58:
  br label %b64

b39:
  %59 = sub nuw nsw i16 159, %52
  %60 = mul nuw nsw i16 %59, %59
  %61 = add nuw i16 %50, %60
  %62 = uitofp i16 %61 to float
  %63 = tail call float @llvm.sqrt.f32(float %62)
  %64 = fpround float %63 to float
  %65 = fcmp ogt float %64, 0.000000e+00
  br i1 %65, label %b41, label %b42

b40:
  %66 = sdiv i32 16384, %80
  %67 = trunc nsw i32 %66 to i16
  %68 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %51
  store i16 %67, ptr %68, !tbaa !4
  %69 = icmp sgt i32 %66, 255
  br i1 %69, label %b58, label %b60

b41:
  %70 = tail call float @llvm.log2.f32(float %64)
  %71 = fmul float %70, 0x40019999A0000000
  %72 = fcmp ult float %71, 3.276750e+04
  br i1 %72, label %b51, label %b50, !prof !113

b42:
  %73 = fcmp oeq float %64, 0.000000e+00
  br i1 %73, label %b49, label %b45

b45:
  %74 = fcmp oeq float %35, 0x40019999A0000000
  br i1 %74, label %b46, label %b48, !prof !84

b46:
  %75 = fneg float %64
  %76 = tail call float @llvm.log2.f32(float %75)
  %77 = fmul float %76, 0x40019999A0000000
  %78 = fcmp ult float %77, 3.276750e+04
  br i1 %78, label %b55, label %b54, !prof !112

b48:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b49:
  %79 = phi float [ %83, %b51 ], [ %89, %b55 ], [ 0.000000e+00, %b42 ]
  %80 = tail call i32 @llvm.lrint.i32.f32(float %79)
  %81 = icmp eq i32 %80, 0
  br i1 %81, label %b56, label %b40, !prof !83

b50:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b51:
  %82 = tail call float @llvm.exp2.f32(float %71)
  %83 = fpround float %82 to float
  br label %b49

b54:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6) cold
  unreachable

b55:
  %84 = and i32 %34, 1
  %85 = icmp eq i32 %84, 0
  %86 = tail call float @llvm.exp2.f32(float %77)
  %87 = fpround float %86 to float
  %88 = fneg float %87
  %89 = select i1 %85, float %87, float %88
  br label %b49

b56:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b58:
  %90 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %51
  store i16 255, ptr %90, !tbaa !4
  br label %b60

b60:
  %91 = add i16 %51, 1
  %92 = add nuw nsw i16 %52, 1
  %exitcond5 = icmp eq i16 %92, 160
  br i1 %exitcond5, label %b37, label %b36

b64:
  %93 = phi i16 [ 639, %58 ], [ %107, %b68 ]
  %94 = phi i16 [ -1920, %58 ], [ %106, %b68 ]
  %95 = phi i16 [ %105, %b68 ], [ -320, %58 ]
  %96 = ashr i16 %95, 15
  %97 = icmp sgt i16 %95, 319
  %98 = sext i1 %97 to i16
  %99 = or i16 %96, %98
  %100 = icmp eq i16 %99, 0
  br i1 %100, label %b67, label %b68

b67:
  %101 = icmp slt i16 %95, 160
  %102 = select i1 %101, i16 %95, i16 %93
  br label %b68

b68:
  %sink1 = phi i16 [ %102, %b67 ], [ 0, %b64 ]
  %103 = getelementptr i8, ptr @"FSIN3%", i16 %94
  %104 = getelementptr i8, ptr %103, i16 2560
  store i16 %sink1, ptr %104, !tbaa !4
  %105 = add nsw i16 %95, 1
  %106 = add nsw i16 %94, 2
  %107 = add nsw i16 %93, -1
  %exitcond7 = icmp eq i16 %106, 0
  br i1 %exitcond7, label %108, label %b64

108:
  br label %b75

b75:
  %109 = phi i16 [ 499, %108 ], [ %125, %b79 ]
  %110 = phi i16 [ -1602, %108 ], [ %124, %b79 ]
  %111 = phi i16 [ %123, %b79 ], [ -300, %108 ]
  %112 = ashr i16 %111, 15
  %113 = icmp sgt i16 %111, 199
  %114 = sext i1 %113 to i16
  %115 = or i16 %112, %114
  %116 = icmp eq i16 %115, 0
  br i1 %116, label %b78, label %b79

b78:
  %117 = icmp sgt i16 %111, 99
  %118 = select i1 %117, i16 %109, i16 %111
  %119 = mul i16 %118, 160
  br label %b79

b79:
  %120 = phi i16 [ 0, %b75 ], [ %119, %b78 ]
  %121 = getelementptr i8, ptr @"FSIN4%", i16 %110
  %122 = getelementptr i8, ptr %121, i16 1640
  store i16 %120, ptr %122, !tbaa !4
  %123 = add nsw i16 %111, 1
  %124 = add nsw i16 %110, 2
  %125 = add nsw i16 %109, -1
  %exitcond8 = icmp eq i16 %124, 0
  br i1 %exitcond8, label %126, label %b75

126:
  br label %b86

b86:
  %127 = phi i16 [ -3586, %126 ], [ %133, %b86 ]
  %128 = phi i16 [ %132, %b86 ], [ 0, %126 ]
  %129 = tail call i16 @llvm.umin.i16(i16 %128, i16 5)
  %130 = getelementptr i8, ptr @"CD%", i16 %127
  %131 = getelementptr i8, ptr %130, i16 3586
  store i16 %129, ptr %131, !tbaa !4
  %132 = add nuw nsw i16 %128, 1
  %133 = add nsw i16 %127, 2
  %exitcond9 = icmp eq i16 %133, 0
  br i1 %exitcond9, label %134, label %b86

134:
  br label %b94

b94:
  %135 = phi i16 [ -6, %134 ], [ %180, %b94 ]
  %136 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %137 = load float, ptr %136
  %138 = fmul float %137, 3.500000e+01
  %139 = fadd float %138, 1.500000e+01
  %140 = tail call float @llvm.rint.f32(float %139)
  %141 = fcmp olt float %139, %140
  %142 = sitofp i1 %141 to float
  %143 = fadd float %140, %142
  %144 = tail call i16 @llvm.lrint.i16.f32(float %143)
  %145 = getelementptr i8, ptr @"DSX%", i16 %135
  %146 = getelementptr i8, ptr %145, i16 8
  store i16 %144, ptr %146, !tbaa !4
  %147 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %148 = load float, ptr %147
  %149 = fmul float %148, 3.500000e+01
  %150 = fadd float %149, 1.500000e+01
  %151 = tail call float @llvm.rint.f32(float %150)
  %152 = fcmp olt float %150, %151
  %153 = sitofp i1 %152 to float
  %154 = fadd float %151, %153
  %155 = tail call i16 @llvm.lrint.i16.f32(float %154)
  %156 = getelementptr i8, ptr @"DSY%", i16 %135
  %157 = getelementptr i8, ptr %156, i16 8
  store i16 %155, ptr %157, !tbaa !4
  %158 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %159 = load float, ptr %158
  %160 = fmul float %159, 8.000000e+01
  %161 = fadd float %160, 8.000000e+01
  %162 = tail call float @llvm.rint.f32(float %161)
  %163 = fcmp olt float %161, %162
  %164 = sitofp i1 %163 to float
  %165 = fadd float %162, %164
  %166 = tail call i16 @llvm.lrint.i16.f32(float %165)
  %167 = getelementptr i8, ptr @"PSX%", i16 %135
  %168 = getelementptr i8, ptr %167, i16 8
  store i16 %166, ptr %168, !tbaa !4
  %169 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$RND0()
  %170 = load float, ptr %169
  %171 = fmul float %170, 5.000000e+01
  %172 = fadd float %171, 5.000000e+01
  %173 = tail call float @llvm.rint.f32(float %172)
  %174 = fcmp olt float %172, %173
  %175 = sitofp i1 %174 to float
  %176 = fadd float %173, %175
  %177 = tail call i16 @llvm.lrint.i16.f32(float %176)
  %178 = getelementptr i8, ptr @"PSY%", i16 %135
  %179 = getelementptr i8, ptr %178, i16 8
  store i16 %177, ptr %179, !tbaa !4
  %180 = add nsw i16 %135, 2
  %exitcond10 = icmp eq i16 %180, 0
  br i1 %exitcond10, label %181, label %b94

181:
  br label %b97

b97:
  %182 = phi i16 [ 40, %181 ], [ %185, %b139 ], [ %185, %b131 ]
  %183 = phi float [ 8.000000e+00, %181 ], [ %205, %b139 ], [ %205, %b131 ]
  %184 = phi float [ 8.000000e+00, %181 ], [ %204, %b139 ], [ %204, %b131 ]
  %185 = add nuw nsw i16 %182, 1
  %186 = fcmp ogt float %183, 1.000000e+00
  %187 = icmp samesign ult i16 %182, 101
  %188 = and i1 %186, %187
  %189 = fadd float %183, -2.500000e-01
  %190 = fpround float %189 to float
  %191 = select i1 %188, float %190, float %183
  %192 = fcmp ogt float %184, 1.000000e+00
  %193 = and i1 %187, %192
  %194 = fadd float %184, -2.500000e-01
  %195 = fpround float %194 to float
  %196 = select i1 %193, float %195, float %184
  %197 = icmp samesign ugt i16 %182, 101
  br i1 %197, label %b107, label %203

b107:
  %198 = fadd float %191, 0x3FB99999A0000000
  %199 = fpround float %198 to float
  %200 = fadd float %196, 0x3FB99999A0000000
  %201 = fpround float %200 to float
  %202 = icmp eq i16 %185, 122
  br i1 %202, label %b2, label %203

203:
  %204 = phi float [ %201, %b107 ], [ %196, %b97 ]
  %205 = phi float [ %199, %b107 ], [ %191, %b97 ]
  %206 = uitofp nneg i16 %185 to float
  br label %b115

b115:
  %207 = phi i16 [ %248, %b126 ], [ -6, %203 ]
  %208 = getelementptr i8, ptr @"PSY%", i16 %207
  %209 = getelementptr i8, ptr %208, i16 8
  %210 = load i16, ptr %209, !tbaa !4
  %211 = sitofp i16 %210 to float
  %212 = fmul float %204, %211
  %213 = tail call i16 @llvm.lrint.i16.f32(float %212)
  %214 = tail call i16 @llvm.smin.i16(i16 %213, i16 300)
  %215 = getelementptr i8, ptr @"DSX%", i16 %207
  %216 = getelementptr i8, ptr %215, i16 8
  %217 = load i16, ptr %216, !tbaa !4
  %218 = sitofp i16 %217 to float
  %219 = fdiv float %206, %218
  %220 = tail call float @llvm.fabs.f32(float %219)
  %221 = fcmp ogt float %220, 0x41E0000000000000
  br i1 %221, label %b123, label %b124, !prof !83

b123:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b124:
  %222 = getelementptr i8, ptr @"PSX%", i16 %207
  %223 = getelementptr i8, ptr %222, i16 8
  %224 = load i16, ptr %223, !tbaa !4
  %225 = sitofp i16 %224 to float
  %226 = fmul float %205, %225
  %227 = tail call i16 @llvm.lrint.i16.f32(float %226)
  %228 = tail call i16 @llvm.smin.i16(i16 %227, i16 320)
  %229 = tail call float @llvm.sin.f32(float %219)
  %230 = sitofp i16 %228 to float
  %231 = fmul float %229, %230
  %232 = tail call i16 @llvm.lrint.i16.f32(float %231)
  %233 = getelementptr i8, ptr @"XP1%", i16 %207
  %234 = getelementptr i8, ptr %233, i16 8
  store i16 %232, ptr %234, !tbaa !4
  %235 = getelementptr i8, ptr @"DSY%", i16 %207
  %236 = getelementptr i8, ptr %235, i16 8
  %237 = load i16, ptr %236, !tbaa !4
  %238 = sitofp i16 %237 to float
  %239 = fdiv float %206, %238
  %240 = tail call float @llvm.fabs.f32(float %239)
  %241 = fcmp ogt float %240, 0x41E0000000000000
  br i1 %241, label %b125, label %b126, !prof !83

b125:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b126:
  %242 = tail call float @llvm.sin.f32(float %239)
  %243 = sitofp i16 %214 to float
  %244 = fmul float %242, %243
  %245 = tail call i16 @llvm.lrint.i16.f32(float %244)
  %246 = getelementptr i8, ptr @"YP1%", i16 %207
  %247 = getelementptr i8, ptr %246, i16 8
  store i16 %245, ptr %247, !tbaa !4
  %248 = add nsw i16 %207, 2
  %exitcond11 = icmp eq i16 %248, 0
  br i1 %exitcond11, label %249, label %b115

249:
  br label %b130

b130:
  %250 = phi i16 [ %330, %b136 ], [ 0, %249 ]
  %251 = phi i16 [ %331, %b136 ], [ 0, %249 ]
  %252 = add nuw nsw i16 %250, -24576
  store i16 %252, ptr @b$seg, !tbaa !2
  %253 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 2), !tbaa !4
  %254 = sub i16 %251, %253
  %255 = getelementptr [2 x i8], ptr @"FSIN4%", i16 %254
  %256 = getelementptr i8, ptr %255, i16 638
  %257 = load i16, ptr %256, !tbaa !4
  store i16 %257, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 2), !tbaa !4
  %258 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 4), !tbaa !4
  %259 = sub i16 %251, %258
  %260 = getelementptr [2 x i8], ptr @"FSIN4%", i16 %259
  %261 = getelementptr i8, ptr %260, i16 638
  %262 = load i16, ptr %261, !tbaa !4
  store i16 %262, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 4), !tbaa !4
  %263 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YP1%", i16 6), !tbaa !4
  %264 = sub i16 %251, %263
  %265 = getelementptr [2 x i8], ptr @"FSIN4%", i16 %264
  %266 = getelementptr i8, ptr %265, i16 638
  %267 = load i16, ptr %266, !tbaa !4
  store i16 %267, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 6), !tbaa !4
  br label %b135

b131:
  %268 = load i16, ptr @"XIT%", !tbaa !2
  switch i16 %268, label %b97 [
    i16 0, label %b137
    i16 1, label %b2
  ]

b135:
  %269 = phi i16 [ %math, %b135 ], [ -320, %b130 ]
  %270 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 2), !tbaa !4
  %271 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 2), !tbaa !4
  %272 = mul i16 %271, -2
  %273 = shl nsw i16 %269, 1
  %274 = add i16 %272, %273
  %275 = getelementptr i8, ptr @"FSIN3%", i16 %274
  %276 = getelementptr i8, ptr %275, i16 1920
  %277 = load i16, ptr %276, !tbaa !4
  %278 = getelementptr [2 x i8], ptr @"SP%", i16 %270
  %279 = getelementptr [2 x i8], ptr %278, i16 %277
  %280 = load i16, ptr %279, !tbaa !4
  %281 = getelementptr inbounds [2 x i8], ptr @"CD%", i16 %280
  %282 = load i16, ptr %281, !tbaa !4
  %283 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 4), !tbaa !4
  %284 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 4), !tbaa !4
  %285 = mul i16 %284, -2
  %286 = shl nsw i16 %269, 1
  %287 = add i16 %285, %286
  %288 = getelementptr i8, ptr @"FSIN3%", i16 %287
  %289 = getelementptr i8, ptr %288, i16 1920
  %290 = load i16, ptr %289, !tbaa !4
  %291 = getelementptr [2 x i8], ptr @"SP%", i16 %283
  %292 = getelementptr [2 x i8], ptr %291, i16 %290
  %293 = load i16, ptr %292, !tbaa !4
  %294 = getelementptr inbounds [2 x i8], ptr @"CD%", i16 %293
  %295 = load i16, ptr %294, !tbaa !4
  %296 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YY%", i16 6), !tbaa !4
  %297 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XP1%", i16 6), !tbaa !4
  %298 = mul i16 %297, -2
  %299 = shl nsw i16 %269, 1
  %300 = add i16 %298, %299
  %301 = getelementptr i8, ptr @"FSIN3%", i16 %300
  %302 = getelementptr i8, ptr %301, i16 1920
  %303 = load i16, ptr %302, !tbaa !4
  %304 = getelementptr [2 x i8], ptr @"SP%", i16 %296
  %305 = getelementptr [2 x i8], ptr %304, i16 %303
  %306 = load i16, ptr %305, !tbaa !4
  %307 = getelementptr inbounds [2 x i8], ptr @"CD%", i16 %306
  %308 = load i16, ptr %307, !tbaa !4
  %309 = getelementptr inbounds [2 x i8], ptr @"EPI6%", i16 %295
  %310 = load i16, ptr %309, !tbaa !4
  %311 = add i16 %310, %282
  %312 = getelementptr inbounds [2 x i8], ptr @"EPI36%", i16 %308
  %313 = load i16, ptr %312, !tbaa !4
  %314 = add i16 %311, %313
  %315 = shl i16 %314, 1
  %316 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R1%", i16 2), !tbaa !2
  %317 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R1%", i16 10), !tbaa !2
  %318 = inttoptr i16 %316 to ptr addrspace(2), !llrm.descriptor !100
  %319 = addrspacecast ptr addrspace(2) %318 to ptr addrspace(1)
  %320 = getelementptr i8, ptr addrspace(1) %319, i16 %317
  %321 = getelementptr i8, ptr addrspace(1) %320, i16 %315
  %322 = load i16, ptr addrspace(1) %321, !tbaa !76
  %323 = trunc i16 %322 to i8
  %324 = load i16, ptr @b$seg, !tbaa !2
  %325 = inttoptr i16 %324 to ptr addrspace(2)
  %326 = addrspacecast ptr addrspace(2) %325 to ptr addrspace(1)
  %327 = getelementptr i8, ptr addrspace(1) %326, i16 %269
  %328 = getelementptr i8, ptr addrspace(1) %327, i16 320
  store volatile i8 %323, ptr addrspace(1) %328
  %329 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %269, i16 1)
  %math = extractvalue { i16, i1 } %329, 0
  %ov = extractvalue { i16, i1 } %329, 1
  br i1 %ov, label %b136, label %b135

b136:
  %330 = add nuw nsw i16 %250, 20
  %331 = add nuw nsw i16 %251, 1
  %exitcond13 = icmp eq i16 %330, 4000
  br i1 %exitcond13, label %b131, label %b130

b137:
  %332 = tail call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %333 = icmp eq i8 %332, 1
  br i1 %333, label %b139.thread, label %b139

b139.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b139:
  %334 = icmp eq i16 %268, 1
  br i1 %334, label %b2, label %b97
}

define cc 1000 void @ROTATE3D(ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %0, ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %1, ptr dereferenceable(4) nonnull noundef nocapture nofree readonly "llrm.reads"="0:4" "llrm.writes"="" %2) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %3 = load float, ptr %0
  %4 = tail call float @llvm.fabs.f32(float %3)
  %5 = fcmp ogt float %4, 0x41E0000000000000
  br i1 %5, label %b2, label %b3, !prof !83

b2:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b3:
  %6 = tail call float @llvm.cos.f32(float %3)
  %7 = fpround float %6 to float
  %8 = load float, ptr %1
  %9 = tail call float @llvm.fabs.f32(float %8)
  %10 = fcmp ogt float %9, 0x41E0000000000000
  br i1 %10, label %b4, label %b5, !prof !83

b4:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b5:
  %11 = tail call float @llvm.cos.f32(float %8)
  %12 = fpround float %11 to float
  %13 = load float, ptr %2
  %14 = tail call float @llvm.fabs.f32(float %13)
  %15 = fcmp ogt float %14, 0x41E0000000000000
  br i1 %15, label %b6, label %b7, !prof !83

b6:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b7:
  %16 = tail call float @llvm.cos.f32(float %13)
  %17 = fpround float %16 to float
  %18 = tail call float @llvm.sin.f32(float %3)
  %19 = fpround float %18 to float
  %20 = tail call float @llvm.sin.f32(float %8)
  %21 = fpround float %20 to float
  %22 = tail call float @llvm.sin.f32(float %13)
  %23 = fpround float %22 to float
  %24 = load i16, ptr @"NDTS%", !tbaa !2
  %25 = add i16 %24, -1
  %26 = icmp slt i16 %25, 0
  br i1 %26, label %b18, label %27

27:
  %28 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"X!", i16 2), !tbaa !2
  %29 = inttoptr i16 %28 to ptr addrspace(2), !llrm.descriptor !101
  %30 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XO%", i16 2), !tbaa !2
  %31 = inttoptr i16 %30 to ptr addrspace(2), !llrm.descriptor !101
  %32 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"ZO%", i16 2), !tbaa !2
  %33 = inttoptr i16 %32 to ptr addrspace(2), !llrm.descriptor !101
  %34 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Z!", i16 2), !tbaa !2
  %35 = inttoptr i16 %34 to ptr addrspace(2), !llrm.descriptor !101
  %36 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Y!", i16 2), !tbaa !2
  %37 = inttoptr i16 %36 to ptr addrspace(2), !llrm.descriptor !101
  %38 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YO%", i16 2), !tbaa !2
  %39 = inttoptr i16 %38 to ptr addrspace(2), !llrm.descriptor !101
  br label %b17

b17:
  %40 = phi i16 [ %88, %b17 ], [ 0, %27 ]
  %41 = phi i16 [ %87, %b17 ], [ %24, %27 ]
  %42 = addrspacecast ptr addrspace(2) %39 to ptr addrspace(1)
  %43 = addrspacecast ptr addrspace(2) %37 to ptr addrspace(1)
  %44 = addrspacecast ptr addrspace(2) %35 to ptr addrspace(1)
  %45 = addrspacecast ptr addrspace(2) %33 to ptr addrspace(1)
  %46 = addrspacecast ptr addrspace(2) %31 to ptr addrspace(1)
  %47 = addrspacecast ptr addrspace(2) %29 to ptr addrspace(1)
  %48 = shl i16 %40, 1
  %49 = getelementptr i8, ptr addrspace(1) %47, i16 %48
  %50 = getelementptr i8, ptr addrspace(1) %46, i16 %40
  %51 = load i16, ptr addrspace(1) %50, !tbaa !20
  %52 = sitofp i16 %51 to float
  %53 = fmul float %12, %52
  %54 = getelementptr i8, ptr addrspace(1) %45, i16 %40
  %55 = load i16, ptr addrspace(1) %54, !tbaa !22
  %56 = sitofp i16 %55 to float
  %57 = fmul float %21, %56
  %58 = fsub float %53, %57
  %59 = fpround float %58 to float
  %60 = shl i16 %40, 1
  %61 = getelementptr i8, ptr addrspace(1) %44, i16 %60
  %62 = fmul float %21, %52
  %63 = fmul float %12, %56
  %64 = fadd float %62, %63
  %65 = fpround float %64 to float
  %66 = shl i16 %40, 1
  %67 = getelementptr i8, ptr addrspace(1) %43, i16 %66
  %68 = getelementptr i8, ptr addrspace(1) %42, i16 %40
  %69 = load i16, ptr addrspace(1) %68, !tbaa !24
  %70 = sitofp i16 %69 to float
  %71 = fmul float %7, %70
  %72 = fmul float %19, %65
  %73 = fsub float %71, %72
  %74 = fpround float %73 to float
  %75 = fmul float %19, %70
  %76 = fmul float %7, %65
  %77 = fadd float %76, %75
  %78 = fpround float %77 to float
  store float %78, ptr addrspace(1) %61, !tbaa !60
  %79 = fmul float %17, %59
  %80 = fmul float %23, %74
  %81 = fsub float %79, %80
  %82 = fpround float %81 to float
  store float %82, ptr addrspace(1) %49, !tbaa !58
  %83 = fmul float %23, %59
  %84 = fmul float %17, %74
  %85 = fadd float %83, %84
  %86 = fpround float %85 to float
  store float %86, ptr addrspace(1) %67, !tbaa !62
  %87 = add i16 %41, -1
  %88 = add i16 %40, 2
  %exitcond = icmp eq i16 %87, 0
  br i1 %exitcond, label %b18, label %b17

b18:
  ret void
}

define cc 1000 void @SAVERECORD() addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" norecurse {
b1:
  %slot = alloca i8
  %view = alloca [4 x i8]
  %slot1 = alloca i8
  %view1 = alloca [4 x i8]
  %slot2 = alloca i8
  %view2 = alloca [4 x i8]
  %slot3 = alloca i8
  %view3 = alloca [4 x i8]
  %0 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 150), !tbaa !4
  %1 = trunc i16 %0 to i8
  store i8 %1, ptr %slot3
  store i16 1, ptr %view3
  %2 = getelementptr inbounds nuw i8, ptr %view3, i16 2
  store ptr %slot3, ptr %2
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr nonnull %view3, ptr @K$)
  call cc 1000 addrspace(1) void @llrm.qb.B$PUT3(i16 2, ptr addrspace(1) addrspacecast (ptr @K$ to ptr addrspace(1)), i16 0)
  %3 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 154), !tbaa !4
  %4 = trunc i16 %3 to i8
  store i8 %4, ptr %slot2
  store i16 1, ptr %view2
  %5 = getelementptr inbounds nuw i8, ptr %view2, i16 2
  store ptr %slot2, ptr %5
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr nonnull %view2, ptr @K$)
  call cc 1000 addrspace(1) void @llrm.qb.B$PUT3(i16 2, ptr addrspace(1) addrspacecast (ptr @K$ to ptr addrspace(1)), i16 0)
  %6 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 144), !tbaa !4
  %7 = trunc i16 %6 to i8
  store i8 %7, ptr %slot1
  store i16 1, ptr %view1
  %8 = getelementptr inbounds nuw i8, ptr %view1, i16 2
  store ptr %slot1, ptr %8
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr nonnull %view1, ptr @K$)
  call cc 1000 addrspace(1) void @llrm.qb.B$PUT3(i16 2, ptr addrspace(1) addrspacecast (ptr @K$ to ptr addrspace(1)), i16 0)
  %9 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"KON%", i16 160), !tbaa !4
  %10 = trunc i16 %9 to i8
  store i8 %10, ptr %slot
  store i16 1, ptr %view
  %11 = getelementptr inbounds nuw i8, ptr %view, i16 2
  store ptr %slot, ptr %11
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr nonnull %view, ptr @K$)
  call cc 1000 addrspace(1) void @llrm.qb.B$PUT3(i16 2, ptr addrspace(1) addrspacecast (ptr @K$ to ptr addrspace(1)), i16 0)
  ret void
}

define cc 1000 void @SETCROSFADEPAL(ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %0, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %1, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %2, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %3, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %4, ptr dereferenceable(18) nonnull noundef nocapture nofree readonly "llrm.reads"="2:4,10:12" "llrm.writes"="" %5) addrspace(1) "llrm-fp-eval"="x87-extended" memory(write, argmem: readwrite, inaccessiblemem: readwrite) nounwind nofree norecurse llrm-end-biased {
b1:
  tail call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %6 = getelementptr inbounds nuw i8, ptr %0, i16 2
  %7 = load i16, ptr %6, !tbaa !2
  %8 = getelementptr inbounds nuw i8, ptr %0, i16 10
  %9 = load i16, ptr %8, !tbaa !2
  %10 = inttoptr i16 %7 to ptr addrspace(2), !llrm.descriptor !102
  %11 = addrspacecast ptr addrspace(2) %10 to ptr addrspace(1)
  %12 = getelementptr inbounds nuw i8, ptr %2, i16 2
  %13 = load i16, ptr %12, !tbaa !2
  %14 = getelementptr inbounds nuw i8, ptr %2, i16 10
  %15 = load i16, ptr %14, !tbaa !2
  %16 = inttoptr i16 %13 to ptr addrspace(2), !llrm.descriptor !102
  %17 = addrspacecast ptr addrspace(2) %16 to ptr addrspace(1)
  %18 = getelementptr inbounds nuw i8, ptr %4, i16 2
  %19 = load i16, ptr %18, !tbaa !2
  %20 = getelementptr inbounds nuw i8, ptr %4, i16 10
  %21 = load i16, ptr %20, !tbaa !2
  %22 = inttoptr i16 %19 to ptr addrspace(2), !llrm.descriptor !102
  %23 = addrspacecast ptr addrspace(2) %22 to ptr addrspace(1)
  %24 = getelementptr i8, ptr addrspace(1) %23, i16 32
  %25 = getelementptr i8, ptr addrspace(1) %24, i16 %21
  %26 = getelementptr i8, ptr addrspace(1) %17, i16 32
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %15
  %28 = getelementptr i8, ptr addrspace(1) %11, i16 32
  %29 = getelementptr i8, ptr addrspace(1) %28, i16 %9
  br label %30

30:
  %31 = phi ptr addrspace(1) [ %70, %b11 ], [ %29, %b1 ]
  %32 = phi ptr addrspace(1) [ %69, %b11 ], [ %27, %b1 ]
  %33 = phi ptr addrspace(1) [ %68, %b11 ], [ %25, %b1 ]
  %34 = phi i16 [ 0, %b1 ], [ %67, %b11 ]
  br label %b10

35:
  %36 = getelementptr inbounds nuw i8, ptr %1, i16 2
  %37 = load i16, ptr %36, !tbaa !2
  %38 = getelementptr inbounds nuw i8, ptr %1, i16 10
  %39 = load i16, ptr %38, !tbaa !2
  %40 = inttoptr i16 %37 to ptr addrspace(2), !llrm.descriptor !102
  %41 = addrspacecast ptr addrspace(2) %40 to ptr addrspace(1)
  %42 = getelementptr inbounds nuw i8, ptr %3, i16 2
  %43 = load i16, ptr %42, !tbaa !2
  %44 = getelementptr inbounds nuw i8, ptr %3, i16 10
  %45 = load i16, ptr %44, !tbaa !2
  %46 = inttoptr i16 %43 to ptr addrspace(2), !llrm.descriptor !102
  %47 = addrspacecast ptr addrspace(2) %46 to ptr addrspace(1)
  %48 = getelementptr inbounds nuw i8, ptr %5, i16 2
  %49 = load i16, ptr %48, !tbaa !2
  %50 = getelementptr inbounds nuw i8, ptr %5, i16 10
  %51 = load i16, ptr %50, !tbaa !2
  %52 = inttoptr i16 %49 to ptr addrspace(2), !llrm.descriptor !102
  %53 = addrspacecast ptr addrspace(2) %52 to ptr addrspace(1)
  %54 = getelementptr i8, ptr addrspace(1) %53, i16 512
  %55 = getelementptr i8, ptr addrspace(1) %54, i16 %51
  %56 = getelementptr i8, ptr addrspace(1) %47, i16 512
  %57 = getelementptr i8, ptr addrspace(1) %56, i16 %45
  %58 = getelementptr i8, ptr addrspace(1) %41, i16 512
  %59 = getelementptr i8, ptr addrspace(1) %58, i16 %39
  br label %b15

b10:
  %60 = phi i16 [ %66, %b10 ], [ 0, %30 ]
  %61 = phi i16 [ %65, %b10 ], [ -32, %30 ]
  %tmp2 = trunc i16 %60 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp2) memory(inaccessiblemem: readwrite)
  %62 = getelementptr i8, ptr addrspace(1) %31, i16 %61
  store i16 %60, ptr addrspace(1) %62, !tbaa !4
  %tmp1 = trunc i16 %60 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp1) memory(inaccessiblemem: readwrite)
  %63 = getelementptr i8, ptr addrspace(1) %32, i16 %61
  store i16 %60, ptr addrspace(1) %63, !tbaa !4
  %tmp = trunc i16 %60 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %tmp) memory(inaccessiblemem: readwrite)
  %64 = getelementptr i8, ptr addrspace(1) %33, i16 %61
  store i16 %60, ptr addrspace(1) %64, !tbaa !4
  %65 = add nsw i16 %61, 2
  %66 = add nuw nsw i16 %60, 4
  %exitcond = icmp eq i16 %65, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  %67 = add nuw nsw i16 %34, 1
  %68 = getelementptr i8, ptr addrspace(1) %33, i16 32
  %69 = getelementptr i8, ptr addrspace(1) %32, i16 32
  %70 = getelementptr i8, ptr addrspace(1) %31, i16 32
  %exitcond1 = icmp eq i16 %67, 16
  br i1 %exitcond1, label %35, label %30

b15:
  %71 = phi i16 [ %79, %b15 ], [ -512, %35 ]
  %72 = phi i16 [ 0, %35 ], [ %78, %b15 ]
  %73 = getelementptr i8, ptr addrspace(1) %59, i16 %71
  %74 = lshr i16 %72, 2
  %75 = and i16 %74, 60
  store i16 %75, ptr addrspace(1) %73, !tbaa !4
  %76 = getelementptr i8, ptr addrspace(1) %57, i16 %71
  store i16 %75, ptr addrspace(1) %76, !tbaa !4
  %77 = getelementptr i8, ptr addrspace(1) %55, i16 %71
  store i16 %75, ptr addrspace(1) %77, !tbaa !4
  %78 = add nuw nsw i16 %72, 1
  %79 = add nsw i16 %71, 2
  %exitcond2 = icmp eq i16 %79, 0
  br i1 %exitcond2, label %b16, label %b15

b16:
  ret void
}

define cc 1000 void @SETPAL(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %1, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %2, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %3, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %4, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %5, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %6, ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %7) addrspace(1) "llrm-fp-eval"="x87-extended" memory(argmem: read, inaccessiblemem: readwrite) nounwind nofree norecurse {
b1:
  %8 = load i16, ptr %1
  %9 = load i16, ptr %0
  %10 = load i16, ptr %2
  %11 = load i16, ptr %3
  %12 = load i16, ptr %4
  %13 = trunc i16 %9 to i8
  tail call void @llrm.ia16.out.i8(i16 968, i8 %13) memory(inaccessiblemem: readwrite)
  %14 = icmp slt i16 %8, %9
  br i1 %14, label %b6, label %15

15:
  %16 = sitofp i16 %12 to float
  %17 = sitofp i16 %11 to float
  %18 = sitofp i16 %10 to float
  %19 = sub i16 %8, %9
  %20 = load i16, ptr %5
  %21 = sub i16 %20, %10
  %22 = sitofp i16 %21 to float
  %23 = sitofp i16 %19 to float
  %24 = fdiv float %22, %23
  %25 = load i16, ptr %6
  %26 = sub i16 %25, %11
  %27 = sitofp i16 %26 to float
  %28 = fdiv float %27, %23
  %29 = load i16, ptr %7
  %30 = sub i16 %29, %12
  %31 = sitofp i16 %30 to float
  %32 = fdiv float %31, %23
  %33 = add i16 %8, 1
  %34 = sub i16 %33, %9
  br label %b5

b5:
  %35 = phi i16 [ %51, %b5 ], [ %34, %15 ]
  %36 = phi float [ %18, %15 ], [ %46, %b5 ]
  %37 = phi float [ %16, %15 ], [ %50, %b5 ]
  %38 = phi float [ %17, %15 ], [ %48, %b5 ]
  %39 = tail call i16 @llvm.lrint.i16.f32(float %36)
  %40 = trunc i16 %39 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %40) memory(inaccessiblemem: readwrite)
  %41 = tail call i16 @llvm.lrint.i16.f32(float %38)
  %42 = trunc i16 %41 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %42) memory(inaccessiblemem: readwrite)
  %43 = tail call i16 @llvm.lrint.i16.f32(float %37)
  %44 = trunc i16 %43 to i8
  tail call void @llrm.ia16.out.i8(i16 969, i8 %44) memory(inaccessiblemem: readwrite)
  %45 = fadd float %36, %24
  %46 = fpround float %45 to float
  %47 = fadd float %38, %28
  %48 = fpround float %47 to float
  %49 = fadd float %37, %32
  %50 = fpround float %49 to float
  %51 = add i16 %35, -1
  %52 = icmp eq i16 %51, 0
  br i1 %52, label %b6, label %b5

b6:
  ret void
}

define cc 1000 void @SPHEREMAPLASMA() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %0 = alloca [4 x i8]
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca i16
  %21 = alloca i16
  %22 = alloca i16
  %23 = alloca i16
  %24 = alloca i16
  %25 = alloca i16
  %26 = alloca i16
  %27 = alloca i16
  %28 = alloca i16
  %29 = alloca i16
  %30 = alloca i16
  %31 = alloca i16
  %32 = alloca i16
  %33 = alloca i16
  %34 = alloca i16
  %35 = alloca i16
  %36 = alloca i16
  %37 = alloca i16
  %38 = alloca i16
  %39 = alloca i16
  %40 = alloca i16
  %41 = alloca i16
  %42 = alloca i16
  %43 = alloca i16
  %44 = alloca i16
  %45 = alloca i16
  %46 = alloca i16
  %47 = alloca i16
  %48 = alloca i16
  %49 = alloca i16
  %50 = alloca i16
  %51 = alloca i16
  %52 = alloca i16
  %53 = alloca i16
  %54 = alloca i16
  %55 = alloca i16
  %56 = alloca i16
  %57 = alloca i16
  %58 = alloca i16
  %59 = alloca i16
  %60 = alloca i16
  %61 = alloca i16
  %62 = alloca i16
  %63 = alloca i16
  %64 = alloca i16
  %65 = alloca i16
  %66 = alloca i16
  %67 = alloca i16
  %68 = alloca i16
  %69 = alloca i16
  %70 = alloca i16
  %71 = alloca i16
  %72 = alloca i16
  call void @llvm.memset.p0.i16(ptr nonnull %0, i8 0, i16 4, i1 false)
  store i16 0, ptr %72
  store i16 31, ptr %71, !tbaa !2
  store i16 0, ptr %70, !tbaa !2
  store i16 0, ptr %69, !tbaa !2
  store i16 0, ptr %68, !tbaa !2
  store i16 63, ptr %67, !tbaa !2
  store i16 0, ptr %66, !tbaa !2
  store i16 0, ptr %65, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %72, ptr %71, ptr %70, ptr %69, ptr %68, ptr %67, ptr %66, ptr %65)
  store i16 32, ptr %64, !tbaa !2
  store i16 63, ptr %63, !tbaa !2
  store i16 63, ptr %62, !tbaa !2
  store i16 0, ptr %61, !tbaa !2
  store i16 0, ptr %60, !tbaa !2
  store i16 63, ptr %59, !tbaa !2
  store i16 0, ptr %58, !tbaa !2
  store i16 63, ptr %57, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %64, ptr %63, ptr %62, ptr %61, ptr %60, ptr %59, ptr %58, ptr %57)
  store i16 64, ptr %56, !tbaa !2
  store i16 95, ptr %55, !tbaa !2
  store i16 63, ptr %54, !tbaa !2
  store i16 0, ptr %53, !tbaa !2
  store i16 63, ptr %52, !tbaa !2
  store i16 0, ptr %51, !tbaa !2
  store i16 63, ptr %50, !tbaa !2
  store i16 63, ptr %49, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %56, ptr %55, ptr %54, ptr %53, ptr %52, ptr %51, ptr %50, ptr %49)
  store i16 96, ptr %48, !tbaa !2
  store i16 127, ptr %47, !tbaa !2
  store i16 0, ptr %46, !tbaa !2
  store i16 63, ptr %45, !tbaa !2
  store i16 63, ptr %44, !tbaa !2
  store i16 0, ptr %43, !tbaa !2
  store i16 0, ptr %42, !tbaa !2
  store i16 0, ptr %41, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %48, ptr %47, ptr %46, ptr %45, ptr %44, ptr %43, ptr %42, ptr %41)
  store i16 128, ptr %40, !tbaa !2
  store i16 159, ptr %39, !tbaa !2
  store i16 0, ptr %38, !tbaa !2
  store i16 0, ptr %37, !tbaa !2
  store i16 31, ptr %36, !tbaa !2
  store i16 31, ptr %35, !tbaa !2
  store i16 0, ptr %34, !tbaa !2
  store i16 31, ptr %33, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %40, ptr %39, ptr %38, ptr %37, ptr %36, ptr %35, ptr %34, ptr %33)
  store i16 160, ptr %32, !tbaa !2
  store i16 191, ptr %31, !tbaa !2
  store i16 31, ptr %30, !tbaa !2
  store i16 0, ptr %29, !tbaa !2
  store i16 31, ptr %28, !tbaa !2
  store i16 31, ptr %27, !tbaa !2
  store i16 0, ptr %26, !tbaa !2
  store i16 63, ptr %25, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %32, ptr %31, ptr %30, ptr %29, ptr %28, ptr %27, ptr %26, ptr %25)
  store i16 192, ptr %24, !tbaa !2
  store i16 223, ptr %23, !tbaa !2
  store i16 31, ptr %22, !tbaa !2
  store i16 0, ptr %21, !tbaa !2
  store i16 63, ptr %20, !tbaa !2
  store i16 0, ptr %19, !tbaa !2
  store i16 47, ptr %18, !tbaa !2
  store i16 63, ptr %17, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %24, ptr %23, ptr %22, ptr %21, ptr %20, ptr %19, ptr %18, ptr %17)
  store i16 224, ptr %16, !tbaa !2
  store i16 254, ptr %15, !tbaa !2
  store i16 0, ptr %14, !tbaa !2
  store i16 47, ptr %13, !tbaa !2
  store i16 63, ptr %12, !tbaa !2
  store i16 0, ptr %11, !tbaa !2
  store i16 0, ptr %10, !tbaa !2
  store i16 31, ptr %9, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %16, ptr %15, ptr %14, ptr %13, ptr %12, ptr %11, ptr %10, ptr %9)
  tail call cc 1000 addrspace(1) void @GETPAL()
  %73 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %74 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %75 = inttoptr i16 %73 to ptr addrspace(2), !llrm.descriptor !103
  %76 = addrspacecast ptr addrspace(2) %75 to ptr addrspace(1)
  %77 = getelementptr i8, ptr addrspace(1) %76, i16 %74
  %78 = getelementptr i8, ptr addrspace(1) %77, i16 510
  store i16 0, ptr addrspace(1) %78, !tbaa !64
  %79 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %80 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %81 = inttoptr i16 %79 to ptr addrspace(2), !llrm.descriptor !103
  %82 = addrspacecast ptr addrspace(2) %81 to ptr addrspace(1)
  %83 = getelementptr i8, ptr addrspace(1) %82, i16 %80
  %84 = getelementptr i8, ptr addrspace(1) %83, i16 510
  store i16 0, ptr addrspace(1) %84, !tbaa !66
  %85 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %86 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %87 = inttoptr i16 %85 to ptr addrspace(2), !llrm.descriptor !103
  %88 = addrspacecast ptr addrspace(2) %87 to ptr addrspace(1)
  %89 = getelementptr i8, ptr addrspace(1) %88, i16 %86
  %90 = getelementptr i8, ptr addrspace(1) %89, i16 510
  store i16 31, ptr addrspace(1) %90, !tbaa !68
  store i16 0, ptr %8, !tbaa !2
  store i16 255, ptr %7, !tbaa !2
  store i16 63, ptr %6, !tbaa !2
  store i16 63, ptr %5, !tbaa !2
  store i16 63, ptr %4, !tbaa !2
  store i16 63, ptr %3, !tbaa !2
  store i16 63, ptr %2, !tbaa !2
  store i16 63, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %8, ptr %7, ptr %6, ptr %5, ptr %4, ptr %3, ptr %2, ptr %1)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string239, ptr nonnull %0)
  call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr nonnull %0, i16 1, i16 -1, i16 32)
  %91 = addrspacecast ptr %0 to ptr addrspace(1)
  br label %b10

b2:
  %92 = phi i16 [ %209, %b56 ], [ %228, %b80 ]
  %93 = icmp eq i16 %226, 0
  br i1 %93, label %b3, label %b84

b3:
  %94 = phi i16 [ %208, %b2 ], [ %278, %b93 ]
  %95 = fadd float %214, %215
  %96 = fpround float %95 to float
  %97 = fcmp ogt float %96, 2.540000e+02
  %98 = fcmp olt float %96, 6.500000e+01
  %99 = or i1 %97, %98
  %100 = fneg float %214
  %101 = select i1 %99, float %100, float %214
  %102 = fadd float %212, %222
  %103 = fpround float %102 to float
  %104 = fadd float %213, %103
  %105 = fpround float %104 to float
  %106 = uitofp nneg i16 %224 to float
  %107 = fcmp ogt float %105, %106
  br i1 %107, label %b98, label %b100

b5:
  %108 = phi i16 [ %424, %b126 ], [ %356, %b116 ]
  %109 = phi i16 [ %420, %b126 ], [ %354, %b116 ]
  %110 = add nuw nsw i16 %355, 1
  %111 = getelementptr i8, ptr %353, i16 -2
  %112 = getelementptr i8, ptr %352, i16 2
  %exitcond10 = icmp eq i16 %110, 200
  br i1 %exitcond10, label %b108, label %b107

b6:
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %0)
  ret void

b10:
  %113 = phi i16 [ %127, %b10 ], [ -32768, %b1 ]
  %114 = phi i32 [ %126, %b10 ], [ 1, %b1 ]
  call cc 1000 addrspace(1) void @llrm.qb.B$GET4(i16 1, i32 %114, ptr addrspace(1) %91, i16 0)
  %115 = getelementptr inbounds i8, ptr %0, i16 2
  %data1 = load ptr, ptr %115
  %byte1 = load i8, ptr %data1
  %116 = zext i8 %byte1 to i16
  %117 = add i32 %114, 1
  call cc 1000 addrspace(1) void @llrm.qb.B$GET4(i16 1, i32 %117, ptr addrspace(1) %91, i16 0)
  %data = load ptr, ptr %115
  %byte = load i8, ptr %data
  %118 = zext i8 %byte to i16
  %119 = shl nuw nsw i16 %118, 7
  %120 = icmp eq i16 %113, -16256
  %121 = zext i1 %120 to i16
  %122 = add nuw nsw i16 %116, %121
  %123 = add nuw i16 %122, %119
  %124 = getelementptr i8, ptr @"SP%", i16 %113
  %125 = getelementptr i8, ptr %124, i16 -32768
  store i16 %123, ptr %125, !tbaa !4
  %126 = add nuw nsw i32 %114, 2
  %127 = add nsw i16 %113, 2
  %exitcond = icmp eq i16 %127, 0
  br i1 %exitcond, label %b11, label %b10

b11:
  call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 0)
  br label %b21

b21:
  %128 = phi i16 [ %142, %b21 ], [ -278, %b11 ]
  %129 = phi i16 [ %141, %b21 ], [ 0, %b11 ]
  %130 = phi i16 [ %140, %b21 ], [ 180, %b11 ]
  %131 = add i16 %128, 98
  %132 = srem i16 %128, 99
  %133 = add i16 %130, %132
  %134 = add i16 %133, 98
  %135 = add i16 %134, %131
  %136 = getelementptr i8, ptr @"DT%", i16 %129
  %137 = getelementptr i8, ptr %136, i16 24
  store i16 %135, ptr %137, !tbaa !4
  %138 = mul i16 %135, 100
  %139 = getelementptr i8, ptr @"DT100%", i16 %129
  store i16 %138, ptr %139, !tbaa !4
  %140 = add nsw i16 %130, -1
  %141 = add nuw nsw i16 %129, 2
  %142 = add nuw nsw i16 %128, 1
  %exitcond1 = icmp eq i16 %140, 0
  br i1 %exitcond1, label %143, label %b21

143:
  br label %b30

b30:
  %144 = phi i16 [ 0, %143 ], [ %159, %b30 ]
  %145 = phi i16 [ 181, %143 ], [ %158, %b30 ]
  %146 = phi i16 [ %157, %b30 ], [ 0, %143 ]
  %147 = add i16 %146, -1
  %148 = srem i16 %147, 99
  %149 = add i16 %145, %148
  %150 = add i16 %149, -180
  %151 = add nsw i16 %150, %146
  %152 = getelementptr i8, ptr @"DT%", i16 %144
  %153 = getelementptr i8, ptr %152, i16 384
  store i16 %151, ptr %153, !tbaa !4
  %154 = mul nsw i16 %151, 100
  %155 = getelementptr i8, ptr @"DT100%", i16 %144
  %156 = getelementptr i8, ptr %155, i16 360
  store i16 %154, ptr %156, !tbaa !4
  %157 = add nuw nsw i16 %146, 1
  %158 = add nsw i16 %145, -1
  %159 = add nuw nsw i16 %144, 2
  %exitcond2 = icmp eq i16 %158, 0
  br i1 %exitcond2, label %160, label %b30

160:
  br label %b36

b36:
  %161 = phi i16 [ -2318, %160 ], [ %173, %b39 ]
  %162 = phi i16 [ %172, %b39 ], [ -640, %160 ]
  %163 = sitofp i16 %162 to float
  %164 = fmul float %163, 6.250000e-02
  %165 = call float @llvm.fabs.f32(float %164)
  %166 = fcmp ogt float %165, 0x41E0000000000000
  br i1 %166, label %b38, label %b39, !prof !83

b38:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b39:
  %167 = call float @llvm.sin.f32(float %164)
  %168 = fmul float %167, 3.100000e+01
  %169 = call i16 @llvm.lrint.i16.f32(float %168)
  %170 = getelementptr i8, ptr @"FSIN2%", i16 %161
  %171 = getelementptr i8, ptr %170, i16 2318
  store i16 %169, ptr %171, !tbaa !4
  %172 = add nsw i16 %162, 1
  %173 = add nsw i16 %161, 2
  %exitcond3 = icmp eq i16 %173, 0
  br i1 %exitcond3, label %174, label %b36

174:
  br label %b43

b43:
  %175 = phi i16 [ -2712, %174 ], [ %187, %b46 ]
  %176 = phi i16 [ %186, %b46 ], [ -640, %174 ]
  %177 = sitofp i16 %176 to float
  %178 = fdiv float %177, 6.300000e+01
  %179 = call float @llvm.fabs.f32(float %178)
  %180 = fcmp ogt float %179, 0x41E0000000000000
  br i1 %180, label %b45, label %b46, !prof !83

b45:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b46:
  %181 = call float @llvm.sin.f32(float %178)
  %182 = fmul float %181, 7.500000e+01
  %183 = call i16 @llvm.lrint.i16.f32(float %182)
  %184 = getelementptr i8, ptr @"FSIN3%", i16 %175
  %185 = getelementptr i8, ptr %184, i16 2712
  store i16 %183, ptr %185, !tbaa !4
  %186 = add nsw i16 %176, 1
  %187 = add nsw i16 %175, 2
  %exitcond4 = icmp eq i16 %187, 0
  br i1 %exitcond4, label %188, label %b43

188:
  br label %b50

b50:
  %189 = phi i16 [ -674, %188 ], [ %196, %b50 ]
  %190 = phi i16 [ %195, %b50 ], [ -168, %188 ]
  %191 = lshr i16 %190, 1
  %192 = and i16 %191, 127
  %193 = getelementptr i8, ptr @"MOD256128%", i16 %189
  %194 = getelementptr i8, ptr %193, i16 674
  store i16 %192, ptr %194, !tbaa !4
  %195 = add nsw i16 %190, 1
  %196 = add nsw i16 %189, 2
  %exitcond5 = icmp eq i16 %196, 0
  br i1 %exitcond5, label %197, label %b50

197:
  br label %b52

b52:
  %198 = call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %199 = call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %198, ptr @$string240)
  %200 = icmp ne i16 %199, 0
  br i1 %200, label %b52, label %201

201:
  %202 = getelementptr i8, ptr @"FSIN2%", i16 1280
  br label %b56

b56:
  %203 = phi i16 [ 0, %201 ], [ %108, %b132 ], [ %108, %b108 ]
  %204 = phi i16 [ 0, %201 ], [ %226, %b132 ], [ %226, %b108 ]
  %205 = phi i16 [ 0, %201 ], [ %spec.store.select1, %b132 ], [ %spec.store.select1, %b108 ]
  %206 = phi i16 [ 0, %201 ], [ %spec.store.select, %b132 ], [ %spec.store.select, %b108 ]
  %207 = phi i16 [ 0, %201 ], [ %216, %b132 ], [ %216, %b108 ]
  %208 = phi i16 [ 0, %201 ], [ %94, %b132 ], [ %94, %b108 ]
  %209 = phi i16 [ 0, %201 ], [ %92, %b132 ], [ %92, %b108 ]
  %210 = phi i16 [ 134, %201 ], [ %224, %b132 ], [ %224, %b108 ]
  %211 = phi float [ 0.000000e+00, %201 ], [ %222, %b132 ], [ %222, %b108 ]
  %212 = phi float [ 0.000000e+00, %201 ], [ %335, %b132 ], [ %335, %b108 ]
  %213 = phi float [ -9.600000e+01, %201 ], [ %336, %b132 ], [ %336, %b108 ]
  %214 = phi float [ 1.000000e+00, %201 ], [ %101, %b132 ], [ %101, %b108 ]
  %215 = phi float [ 9.100000e+01, %201 ], [ %96, %b132 ], [ %96, %b108 ]
  %216 = add i16 %207, 1
  %217 = add i16 %206, 1
  %218 = add i16 %205, 1
  %219 = icmp eq i16 %217, 101
  %spec.store.select = select i1 %219, i16 0, i16 %217
  %220 = icmp eq i16 %218, 396
  %spec.store.select1 = select i1 %220, i16 0, i16 %218
  %221 = icmp eq i16 %216, 26
  %222 = select i1 %221, float 0x3F947AE140000000, float %211
  %223 = icmp eq i16 %216, 102
  %224 = select i1 %223, i16 654, i16 %210
  %225 = icmp eq i16 %216, 128
  %226 = select i1 %225, i16 1, i16 %204
  %227 = icmp slt i16 %209, 26
  br i1 %227, label %b73, label %b2

b73:
  %228 = add nsw i16 %209, 1
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %229 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %230 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %231 = inttoptr i16 %229 to ptr addrspace(2), !llrm.descriptor !103
  %232 = addrspacecast ptr addrspace(2) %231 to ptr addrspace(1)
  %233 = sitofp i16 %228 to float
  %234 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %235 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %236 = inttoptr i16 %234 to ptr addrspace(2), !llrm.descriptor !103
  %237 = addrspacecast ptr addrspace(2) %236 to ptr addrspace(1)
  %238 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %239 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %240 = inttoptr i16 %238 to ptr addrspace(2), !llrm.descriptor !103
  %241 = addrspacecast ptr addrspace(2) %240 to ptr addrspace(1)
  %242 = getelementptr i8, ptr addrspace(1) %241, i16 520
  %243 = getelementptr i8, ptr addrspace(1) %242, i16 %239
  %244 = getelementptr i8, ptr addrspace(1) %237, i16 520
  %245 = getelementptr i8, ptr addrspace(1) %244, i16 %235
  %246 = getelementptr i8, ptr addrspace(1) %232, i16 520
  %247 = getelementptr i8, ptr addrspace(1) %246, i16 %230
  br label %b80

b80:
  %248 = phi i16 [ %276, %b80 ], [ -520, %b73 ]
  %249 = getelementptr i8, ptr addrspace(1) %247, i16 %248
  %250 = load i16, ptr addrspace(1) %249, !tbaa !64
  %251 = add i16 %250, -63
  %252 = sitofp i16 %251 to float
  %253 = fdiv float %252, 2.600000e+01
  %254 = fmul float %253, %233
  %255 = fadd float %254, 6.300000e+01
  %256 = call i16 @llvm.lrint.i16.f32(float %255)
  %257 = trunc i16 %256 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %257) memory(inaccessiblemem: readwrite)
  %258 = getelementptr i8, ptr addrspace(1) %245, i16 %248
  %259 = load i16, ptr addrspace(1) %258, !tbaa !66
  %260 = add i16 %259, -63
  %261 = sitofp i16 %260 to float
  %262 = fdiv float %261, 2.600000e+01
  %263 = fmul float %262, %233
  %264 = fadd float %263, 6.300000e+01
  %265 = call i16 @llvm.lrint.i16.f32(float %264)
  %266 = trunc i16 %265 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %266) memory(inaccessiblemem: readwrite)
  %267 = getelementptr i8, ptr addrspace(1) %243, i16 %248
  %268 = load i16, ptr addrspace(1) %267, !tbaa !68
  %269 = add i16 %268, -63
  %270 = sitofp i16 %269 to float
  %271 = fdiv float %270, 2.600000e+01
  %272 = fmul float %271, %233
  %273 = fadd float %272, 6.300000e+01
  %274 = call i16 @llvm.lrint.i16.f32(float %273)
  %275 = trunc i16 %274 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %275) memory(inaccessiblemem: readwrite)
  %276 = add nsw i16 %248, 20
  %exitcond6 = icmp eq i16 %276, 0
  br i1 %exitcond6, label %b2, label %b80

b84:
  %277 = icmp slt i16 %208, 26
  br i1 %277, label %b86, label %b6

b86:
  %278 = add nsw i16 %208, 1
  call void @llrm.ia16.out.i8(i16 968, i8 0) memory(inaccessiblemem: readwrite)
  %279 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 2), !tbaa !2
  %280 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"R%", i16 10), !tbaa !2
  %281 = inttoptr i16 %279 to ptr addrspace(2), !llrm.descriptor !103
  %282 = addrspacecast ptr addrspace(2) %281 to ptr addrspace(1)
  %283 = sitofp i16 %278 to float
  %284 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 2), !tbaa !2
  %285 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"G%", i16 10), !tbaa !2
  %286 = inttoptr i16 %284 to ptr addrspace(2), !llrm.descriptor !103
  %287 = addrspacecast ptr addrspace(2) %286 to ptr addrspace(1)
  %288 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 2), !tbaa !2
  %289 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"B%", i16 10), !tbaa !2
  %290 = inttoptr i16 %288 to ptr addrspace(2), !llrm.descriptor !103
  %291 = addrspacecast ptr addrspace(2) %290 to ptr addrspace(1)
  %292 = getelementptr i8, ptr addrspace(1) %291, i16 520
  %293 = getelementptr i8, ptr addrspace(1) %292, i16 %289
  %294 = getelementptr i8, ptr addrspace(1) %287, i16 520
  %295 = getelementptr i8, ptr addrspace(1) %294, i16 %285
  %296 = getelementptr i8, ptr addrspace(1) %282, i16 520
  %297 = getelementptr i8, ptr addrspace(1) %296, i16 %280
  br label %b93

b93:
  %298 = phi i16 [ %329, %b93 ], [ -520, %b86 ]
  %299 = getelementptr i8, ptr addrspace(1) %297, i16 %298
  %300 = load i16, ptr addrspace(1) %299, !tbaa !64
  %301 = sub i16 0, %300
  %302 = sitofp i16 %301 to float
  %303 = fdiv float %302, 2.600000e+01
  %304 = fmul float %303, %283
  %305 = sitofp i16 %300 to float
  %306 = fadd float %304, %305
  %307 = call i16 @llvm.lrint.i16.f32(float %306)
  %308 = trunc i16 %307 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %308) memory(inaccessiblemem: readwrite)
  %309 = getelementptr i8, ptr addrspace(1) %295, i16 %298
  %310 = load i16, ptr addrspace(1) %309, !tbaa !66
  %311 = sub i16 0, %310
  %312 = sitofp i16 %311 to float
  %313 = fdiv float %312, 2.600000e+01
  %314 = fmul float %313, %283
  %315 = sitofp i16 %310 to float
  %316 = fadd float %314, %315
  %317 = call i16 @llvm.lrint.i16.f32(float %316)
  %318 = trunc i16 %317 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %318) memory(inaccessiblemem: readwrite)
  %319 = getelementptr i8, ptr addrspace(1) %293, i16 %298
  %320 = load i16, ptr addrspace(1) %319, !tbaa !68
  %321 = sub i16 0, %320
  %322 = sitofp i16 %321 to float
  %323 = fdiv float %322, 2.600000e+01
  %324 = fmul float %323, %283
  %325 = sitofp i16 %320 to float
  %326 = fadd float %324, %325
  %327 = call i16 @llvm.lrint.i16.f32(float %326)
  %328 = trunc i16 %327 to i8
  call void @llrm.ia16.out.i8(i16 969, i8 %328) memory(inaccessiblemem: readwrite)
  %329 = add nsw i16 %298, 20
  %exitcond7 = icmp eq i16 %329, 0
  br i1 %exitcond7, label %b3, label %b93

b98:
  %330 = fsub float %105, %103
  %331 = fpround float %330 to float
  %332 = fneg float %103
  %333 = fmul float %332, 0x3FE99999A0000000
  %334 = fpround float %333 to float
  br label %b100

b100:
  %335 = phi float [ %334, %b98 ], [ %103, %b3 ]
  %336 = phi float [ %331, %b98 ], [ %105, %b3 ]
  %337 = call i16 @llvm.lrint.i16.f32(float %96)
  %338 = call i16 @llvm.lrint.i16.f32(float %336)
  %339 = add i16 %338, -63
  %340 = icmp ult i16 %339, -127
  br i1 %340, label %b103, label %b101

b101:
  %341 = mul nsw i16 %339, -128
  %342 = add nsw i16 %341, -1
  br label %b103

b103:
  %343 = phi i16 [ %342, %b101 ], [ -1, %b100 ]
  %344 = add i16 %338, -64
  %345 = add i16 %338, 65
  %346 = add i16 %337, -64
  %347 = add i16 %337, 65
  %invariant.gep3 = getelementptr [2 x i8], ptr @"FSIN3%", i16 %spec.store.select1
  %348 = add i16 %337, -63
  %349 = mul i16 %spec.store.select, -2
  %350 = getelementptr i8, ptr %202, i16 %349
  %351 = shl i16 %spec.store.select1, 1
  br label %b107

b107:
  %352 = phi ptr [ %112, %b5 ], [ %202, %b103 ]
  %353 = phi ptr [ %111, %b5 ], [ %350, %b103 ]
  %354 = phi i16 [ %343, %b103 ], [ %109, %b5 ]
  %355 = phi i16 [ 0, %b103 ], [ %110, %b5 ]
  %356 = phi i16 [ %203, %b103 ], [ %108, %b5 ]
  %357 = mul nuw nsw i16 %355, 20
  %358 = add nuw nsw i16 %357, -24576
  store i16 %358, ptr @b$seg, !tbaa !2
  %359 = icmp sgt i16 %355, %344
  %360 = icmp slt i16 %355, %345
  %361 = and i1 %359, %360
  br i1 %361, label %362, label %365

362:
  %363 = mul i16 %354, 2
  %364 = getelementptr i8, ptr @"SP%", i16 %363
  br label %b122

365:
  %gep3 = getelementptr [2 x i8], ptr %invariant.gep3, i16 %355
  br label %b116

b108:
  %366 = load i16, ptr @"XIT%", !tbaa !2
  switch i16 %366, label %b56 [
    i16 0, label %b130
    i16 1, label %b6
  ]

b116:
  %367 = phi i16 [ 0, %365 ], [ %400, %b116 ]
  %368 = shl nuw nsw i16 %367, 1
  %369 = getelementptr i8, ptr @"FSIN2%", i16 %368
  %370 = getelementptr i8, ptr %369, i16 1280
  %371 = load i16, ptr %370, !tbaa !4
  %372 = getelementptr i8, ptr %gep3, i16 1280
  %373 = load i16, ptr %372, !tbaa !4
  %374 = shl nuw nsw i16 %367, 1
  %375 = getelementptr i8, ptr %352, i16 %374
  %376 = load i16, ptr %375, !tbaa !4
  %377 = shl nuw nsw i16 %367, 1
  %378 = getelementptr i8, ptr @"FSIN3%", i16 %351
  %379 = getelementptr i8, ptr %378, i16 %377
  %380 = getelementptr i8, ptr %379, i16 1280
  %381 = load i16, ptr %380, !tbaa !4
  %382 = shl nuw nsw i16 %367, 1
  %383 = getelementptr i8, ptr %353, i16 %382
  %384 = load i16, ptr %383, !tbaa !4
  %385 = sub i16 %381, %384
  %386 = getelementptr [2 x i8], ptr @"FSIN2%", i16 %385
  %387 = getelementptr i8, ptr %386, i16 1280
  %388 = load i16, ptr %387, !tbaa !4
  %389 = getelementptr [2 x i8], ptr @"MOD256128%", i16 %371
  %390 = getelementptr [2 x i8], ptr %389, i16 %373
  %391 = getelementptr [2 x i8], ptr %390, i16 %376
  %392 = getelementptr [2 x i8], ptr %391, i16 %388
  %393 = getelementptr i8, ptr %392, i16 336
  %394 = load i16, ptr %393, !tbaa !4
  %395 = trunc i16 %394 to i8
  %396 = load i16, ptr @b$seg, !tbaa !2
  %397 = inttoptr i16 %396 to ptr addrspace(2)
  %398 = addrspacecast ptr addrspace(2) %397 to ptr addrspace(1)
  %399 = getelementptr i8, ptr addrspace(1) %398, i16 %367
  store volatile i8 %395, ptr addrspace(1) %399
  %400 = add nuw nsw i16 %367, 1
  %exitcond8 = icmp eq i16 %400, 320
  br i1 %exitcond8, label %b5, label %b116

b122:
  %401 = phi ptr [ %416, %b126 ], [ %364, %362 ]
  %402 = phi i16 [ %420, %b126 ], [ %354, %362 ]
  %403 = phi i16 [ %456, %b126 ], [ 0, %362 ]
  %404 = phi i16 [ %424, %b126 ], [ %356, %362 ]
  %405 = icmp sgt i16 %403, %346
  %406 = icmp slt i16 %403, %347
  %407 = and i1 %405, %406
  br i1 %407, label %b124, label %b126

b124:
  %408 = add i16 %402, 1
  %409 = getelementptr i8, ptr %401, i16 2
  %410 = load i16, ptr %409, !tbaa !4
  %411 = sdiv i16 %410, 128
  %412 = mul i16 %411, -128
  %413 = add i16 %348, %410
  %414 = add i16 %413, %412
  %415 = add i16 %411, %339
  br label %b126

b126:
  %416 = phi ptr [ %409, %b124 ], [ %401, %b122 ]
  %417 = phi i16 [ 128, %b124 ], [ %404, %b122 ]
  %418 = phi i16 [ %414, %b124 ], [ %403, %b122 ]
  %419 = phi i16 [ %415, %b124 ], [ %355, %b122 ]
  %420 = phi i16 [ %408, %b124 ], [ %402, %b122 ]
  %421 = icmp eq i16 %403, %418
  %422 = icmp eq i16 %419, %355
  %423 = and i1 %421, %422
  %424 = select i1 %423, i16 0, i16 %417
  %425 = getelementptr [2 x i8], ptr @"FSIN2%", i16 %418
  %426 = getelementptr i8, ptr %425, i16 1280
  %427 = load i16, ptr %426, !tbaa !4
  %gep1 = getelementptr [2 x i8], ptr %invariant.gep3, i16 %419
  %428 = getelementptr i8, ptr %gep1, i16 1280
  %429 = load i16, ptr %428, !tbaa !4
  %430 = getelementptr [2 x i8], ptr %425, i16 %419
  %431 = getelementptr i8, ptr %430, i16 1280
  %432 = load i16, ptr %431, !tbaa !4
  %gep2 = getelementptr [2 x i8], ptr %invariant.gep3, i16 %418
  %433 = getelementptr i8, ptr %gep2, i16 1280
  %434 = load i16, ptr %433, !tbaa !4
  %435 = add i16 %spec.store.select, %419
  %436 = sub i16 %418, %435
  %437 = getelementptr [2 x i8], ptr @"FSIN2%", i16 %436
  %438 = getelementptr i8, ptr %437, i16 1280
  %439 = load i16, ptr %438, !tbaa !4
  %440 = sub i16 %434, %439
  %441 = getelementptr [2 x i8], ptr @"FSIN2%", i16 %440
  %442 = getelementptr i8, ptr %441, i16 1280
  %443 = load i16, ptr %442, !tbaa !4
  %444 = getelementptr [2 x i8], ptr @"MOD256128%", i16 %427
  %445 = getelementptr [2 x i8], ptr %444, i16 %429
  %446 = getelementptr [2 x i8], ptr %445, i16 %432
  %447 = getelementptr [2 x i8], ptr %446, i16 %443
  %448 = getelementptr i8, ptr %447, i16 336
  %449 = load i16, ptr %448, !tbaa !4
  %450 = add i16 %449, %424
  %451 = trunc i16 %450 to i8
  %452 = load i16, ptr @b$seg, !tbaa !2
  %453 = inttoptr i16 %452 to ptr addrspace(2)
  %454 = addrspacecast ptr addrspace(2) %453 to ptr addrspace(1)
  %455 = getelementptr i8, ptr addrspace(1) %454, i16 %403
  store volatile i8 %451, ptr addrspace(1) %455
  %456 = add nuw nsw i16 %403, 1
  %exitcond9 = icmp eq i16 %456, 320
  br i1 %exitcond9, label %b5, label %b122

b130:
  %457 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %458 = icmp eq i8 %457, 1
  br i1 %458, label %b132.thread, label %b132

b132.thread:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b6

b132:
  %459 = icmp eq i16 %366, 1
  br i1 %459, label %b6, label %b56
}

define cc 1000 void @SUCKING() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$CSCN(i16 1, i16 13, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$COLR(i16 1, i16 15, i16 2)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LOCT(i16 1, i16 1, i16 1, i16 1, i16 4)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string243)
  br label %0

0:
  %1 = phi i16 [ %20, %b11 ], [ 118, %b1 ]
  %2 = phi i16 [ 7, %b1 ], [ %math, %b11 ]
  %3 = add nuw nsw i16 %2, 1
  %4 = shl nuw nsw i16 %2, 4
  %5 = add nuw nsw i16 %4, 32
  %6 = uitofp nneg i16 %5 to float
  %7 = shl nuw nsw i16 %3, 4
  %8 = add nuw nsw i16 %7, 32
  %9 = uitofp nneg i16 %8 to float
  br label %b10

b6:
  ret void

b10:
  %10 = phi i16 [ %33, %b13 ], [ 112, %0 ]
  %11 = phi i16 [ 111, %0 ], [ %32, %b13 ]
  %12 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$PNI2(i16 %11, i16 %2)
  %13 = add i16 %1, %11
  %14 = add i16 %13, -111
  %15 = sitofp i16 %14 to float
  %16 = fdiv float %15, 4.500000e+01
  %17 = tail call float @llvm.fabs.f32(float %16)
  %18 = fcmp ogt float %17, 0x41E0000000000000
  br i1 %18, label %b12, label %b13, !prof !83

b11:
  %19 = call { i16, i1 } @llvm.usub.with.overflow.i16(i16 %2, i16 1)
  %math = extractvalue { i16, i1 } %19, 0
  %ov = extractvalue { i16, i1 } %19, 1
  %20 = add nsw i16 %1, -1
  br i1 %ov, label %b6, label %0

b12:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b13:
  %21 = mul i16 %12, %3
  %22 = tail call float @llvm.sin.f32(float %16)
  %23 = sitofp i16 %21 to float
  %24 = fmul float %22, %23
  %25 = tail call i16 @llvm.lrint.i16.f32(float %24)
  %26 = uitofp nneg i16 %11 to float
  %27 = fmul float %26, 0x4006666660000000
  %28 = fpround float %27 to float
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N1R4(float %28, float %6)
  %29 = uitofp nneg i16 %10 to float
  %30 = fmul float %29, 0x4006666660000000
  %31 = fpround float %30 to float
  tail call cc 1000 addrspace(1) void @llrm.qb.B$N2R4(float %31, float %9)
  tail call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 %25, i16 -1, i16 2)
  %32 = add nsw i16 %11, -1
  %33 = add nsw i16 %10, -1
  %34 = icmp eq i16 %33, 0
  br i1 %34, label %b11, label %b10
}

define cc 1000 void @TRANSLATE3D() addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %0 = load i16, ptr @"NDTS%", !tbaa !2
  %1 = add i16 %0, -1
  %2 = icmp slt i16 %1, 0
  br i1 %2, label %b19, label %3

3:
  %4 = load i16, ptr @"OBJ%", !tbaa !2
  %5 = icmp sgt i16 %4, 4
  %6 = icmp eq i16 %4, 4
  %7 = and i16 %4, -2
  %8 = icmp eq i16 %7, 2
  %9 = icmp eq i16 %4, 1
  %10 = zext i1 %9 to i16
  %11 = select i1 %8, i16 4, i16 %10
  %12 = select i1 %6, i16 16, i16 %11
  %13 = select i1 %5, i16 8, i16 %12
  %14 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"XS%", i16 2), !tbaa !2
  %15 = inttoptr i16 %14 to ptr addrspace(2), !llrm.descriptor !104
  %16 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"YS%", i16 2), !tbaa !2
  %17 = inttoptr i16 %16 to ptr addrspace(2), !llrm.descriptor !104
  %18 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Z!", i16 2), !tbaa !2
  %19 = inttoptr i16 %18 to ptr addrspace(2), !llrm.descriptor !104
  %20 = uitofp nneg i16 %13 to float
  %21 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"X!", i16 2), !tbaa !2
  %22 = inttoptr i16 %21 to ptr addrspace(2), !llrm.descriptor !104
  %23 = load i16, ptr getelementptr inbounds nuw (i8, ptr @"Y!", i16 2), !tbaa !2
  %24 = inttoptr i16 %23 to ptr addrspace(2), !llrm.descriptor !104
  br label %b18

b2:
  %25 = add i16 %28, 2
  %26 = add i16 %27, -1
  %exitcond = icmp eq i16 %26, 0
  br i1 %exitcond, label %b19, label %b18

b18:
  %27 = phi i16 [ %26, %b2 ], [ %0, %3 ]
  %28 = phi i16 [ %25, %b2 ], [ 0, %3 ]
  %29 = addrspacecast ptr addrspace(2) %19 to ptr addrspace(1)
  %30 = addrspacecast ptr addrspace(2) %17 to ptr addrspace(1)
  %31 = addrspacecast ptr addrspace(2) %15 to ptr addrspace(1)
  %32 = getelementptr i8, ptr addrspace(1) %31, i16 %28
  %33 = getelementptr i8, ptr addrspace(1) %32, i16 8194
  %34 = getelementptr i8, ptr addrspace(1) %31, i16 %28
  %35 = load i16, ptr addrspace(1) %34, !tbaa !70
  store i16 %35, ptr addrspace(1) %33, !tbaa !70
  %36 = getelementptr i8, ptr addrspace(1) %30, i16 %28
  %37 = getelementptr i8, ptr addrspace(1) %36, i16 8194
  %38 = getelementptr i8, ptr addrspace(1) %30, i16 %28
  %39 = load i16, ptr addrspace(1) %38, !tbaa !72
  store i16 %39, ptr addrspace(1) %37, !tbaa !72
  %40 = shl i16 %28, 1
  %41 = getelementptr i8, ptr addrspace(1) %29, i16 %40
  %42 = load float, ptr addrspace(1) %41, !tbaa !60
  %43 = fcmp ugt float %42, %20
  br i1 %43, label %b22, label %b2

b19:
  ret void

b22:
  %44 = addrspacecast ptr addrspace(2) %15 to ptr addrspace(1)
  %45 = addrspacecast ptr addrspace(2) %17 to ptr addrspace(1)
  %46 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %47 = addrspacecast ptr addrspace(2) %22 to ptr addrspace(1)
  %48 = shl i16 %28, 1
  %49 = getelementptr i8, ptr addrspace(1) %47, i16 %48
  %50 = load float, ptr addrspace(1) %49, !tbaa !58
  %51 = fmul float %50, 2.560000e+02
  %52 = fdiv float %51, %42
  %53 = tail call i16 @llvm.lrint.i16.f32(float %52)
  %54 = getelementptr i8, ptr addrspace(1) %44, i16 %28
  store i16 %53, ptr addrspace(1) %54, !tbaa !70
  %55 = shl i16 %28, 1
  %56 = getelementptr i8, ptr addrspace(1) %46, i16 %55
  %57 = load float, ptr addrspace(1) %56, !tbaa !62
  %58 = fmul float %57, 2.560000e+02
  %59 = fdiv float %58, %42
  %60 = tail call i16 @llvm.lrint.i16.f32(float %59)
  %61 = getelementptr i8, ptr addrspace(1) %45, i16 %28
  store i16 %60, ptr addrspace(1) %61, !tbaa !72
  br label %b2
}

define cc 1000 void @ZOOMDISTORT() addrspace(1) noinline runtimeframe "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca i16
  %21 = alloca i16
  %22 = alloca i16
  %23 = alloca i16
  %24 = alloca i16
  %25 = alloca i16
  %26 = alloca i16
  %27 = alloca i16
  %28 = alloca i16
  %29 = alloca i16
  %30 = alloca i16
  %31 = alloca i16
  %32 = alloca [4 x i8]
  %33 = alloca [4 x i8]
  %34 = alloca [22 x i8]
  store i16 0, ptr %0
  store i16 0, ptr %1
  store i16 0, ptr %2
  store i16 0, ptr %3
  store i16 0, ptr %4
  store i16 0, ptr %5
  store i16 0, ptr %6
  store i16 0, ptr %7
  store i16 0, ptr %8
  store i16 0, ptr %9
  store i16 0, ptr %10
  store i16 0, ptr %11
  store i16 0, ptr %12
  store i16 0, ptr %13
  store i16 0, ptr %14
  store i16 0, ptr %15
  store i16 0, ptr %16
  store i16 0, ptr %17
  store i16 0, ptr %18
  store i16 0, ptr %19
  store i16 0, ptr %20
  store i16 0, ptr %21
  store i16 0, ptr %22
  store i16 0, ptr %23
  store i16 0, ptr %24
  store i16 0, ptr %25
  store i16 0, ptr %26
  store i16 0, ptr %27
  store i16 0, ptr %28
  store i16 0, ptr %29
  store i16 0, ptr %30
  store i16 0, ptr %31
  call void @llvm.memset.p0.i16(ptr nonnull %32, i8 0, i16 4, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %33, i8 0, i16 4, i1 false)
  call void @llvm.memset.p0.i16(ptr nonnull %34, i8 0, i16 22, i1 false)
  br label %b3

35:
  store i16 1, ptr @"XIT%", !tbaa !2
  br label %b2

b2:
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %33)
  call cc 1000 addrspace(1) void @llrm.qb.B$STDL(ptr nonnull %32)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %34)
  ret void

b3:
  %36 = tail call cc 1000 addrspace(1) ptr @llrm.qb.B$INKY()
  %37 = tail call cc 1000 addrspace(1) i16 @llrm.qb.B$SCMP(ptr %36, ptr @$string245)
  %38 = icmp ne i16 %37, 0
  br i1 %38, label %b3, label %b5

b5:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SCLS(i16 -1)
  br label %b9

b9:
  %39 = phi i16 [ %51, %b12 ], [ -2318, %b5 ]
  %40 = phi i16 [ -640, %b5 ], [ %50, %b12 ]
  %41 = sitofp i16 %40 to float
  %42 = fmul float %41, 6.250000e-02
  %43 = tail call float @llvm.fabs.f32(float %42)
  %44 = fcmp ogt float %43, 0x41E0000000000000
  br i1 %44, label %b11, label %b12, !prof !83

b11:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b12:
  %45 = tail call float @llvm.sin.f32(float %42)
  %46 = fmul float %45, 3.100000e+01
  %47 = tail call i16 @llvm.lrint.i16.f32(float %46)
  %48 = getelementptr i8, ptr @"FSIN2%", i16 %39
  %49 = getelementptr i8, ptr %48, i16 2318
  store i16 %47, ptr %49, !tbaa !4
  %50 = add nsw i16 %40, 1
  %51 = add nsw i16 %39, 2
  %exitcond = icmp eq i16 %51, 0
  br i1 %exitcond, label %52, label %b9

52:
  br label %b16

b16:
  %53 = phi i16 [ -2712, %52 ], [ %65, %b19 ]
  %54 = phi i16 [ %64, %b19 ], [ -640, %52 ]
  %55 = sitofp i16 %54 to float
  %56 = fdiv float %55, 6.300000e+01
  %57 = tail call float @llvm.fabs.f32(float %56)
  %58 = fcmp ogt float %57, 0x41E0000000000000
  br i1 %58, label %b18, label %b19, !prof !83

b18:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b19:
  %59 = tail call float @llvm.sin.f32(float %56)
  %60 = fmul float %59, 7.500000e+01
  %61 = tail call i16 @llvm.lrint.i16.f32(float %60)
  %62 = getelementptr i8, ptr @"FSIN3%", i16 %53
  %63 = getelementptr i8, ptr %62, i16 2712
  store i16 %61, ptr %63, !tbaa !4
  %64 = add nsw i16 %54, 1
  %65 = add nsw i16 %53, 2
  %exitcond1 = icmp eq i16 %65, 0
  br i1 %exitcond1, label %66, label %b16

66:
  br label %b23

b23:
  %67 = phi i16 [ -1176, %66 ], [ %79, %b26 ]
  %68 = phi i16 [ %78, %b26 ], [ -48, %66 ]
  %69 = sitofp i16 %68 to float
  %70 = fdiv float %69, 3.500000e+01
  %71 = tail call float @llvm.fabs.f32(float %70)
  %72 = fcmp ogt float %71, 0x41E0000000000000
  br i1 %72, label %b25, label %b26, !prof !83

b25:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b26:
  %73 = tail call float @llvm.sin.f32(float %70)
  %74 = fmul float %73, 2.400000e+01
  %75 = tail call i16 @llvm.lrint.i16.f32(float %74)
  %76 = getelementptr i8, ptr @"FSIN1%", i16 %67
  %77 = getelementptr i8, ptr %76, i16 1176
  store i16 %75, ptr %77, !tbaa !4
  %78 = add nsw i16 %68, 1
  %79 = add nsw i16 %67, 2
  %exitcond2 = icmp eq i16 %79, 0
  br i1 %exitcond2, label %80, label %b23

80:
  br label %b30

b30:
  %81 = phi i16 [ -1844, %80 ], [ %98, %b33 ]
  %82 = phi i16 [ %97, %b33 ], [ -319, %80 ]
  %83 = sitofp i16 %82 to float
  %84 = fdiv float %83, 4.500000e+01
  %85 = tail call float @llvm.fabs.f32(float %84)
  %86 = fcmp ogt float %85, 0x41E0000000000000
  br i1 %86, label %b32, label %b33, !prof !83

b31:
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 -160, i16 160, i16 -48, i16 48, i16 2, i16 258, ptr nonnull %34)
  %87 = getelementptr inbounds nuw i8, ptr %34, i16 2
  %88 = load i16, ptr %87, !tbaa !2
  %89 = inttoptr i16 %88 to ptr addrspace(2), !llrm.descriptor !105
  %90 = addrspacecast ptr addrspace(2) %89 to ptr addrspace(1)
  %91 = getelementptr i8, ptr addrspace(1) %90, i16 642
  br label %99

b32:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b33:
  %92 = tail call float @llvm.sin.f32(float %84)
  %93 = fmul float %92, 2.400000e+01
  %94 = tail call i16 @llvm.lrint.i16.f32(float %93)
  %95 = getelementptr i8, ptr @"FSIN4%", i16 %81
  %96 = getelementptr i8, ptr %95, i16 1844
  store i16 %94, ptr %96, !tbaa !4
  %97 = add nsw i16 %82, 1
  %98 = add nsw i16 %81, 2
  %exitcond3 = icmp eq i16 %98, 0
  br i1 %exitcond3, label %b31, label %b30

99:
  %100 = phi ptr addrspace(1) [ %110, %b43 ], [ %91, %b31 ]
  %IV.S.1 = phi float [ -4.800000e+01, %b31 ], [ %IV.S.next.1, %b43 ]
  %101 = phi i16 [ -48, %b31 ], [ %109, %b43 ]
  %102 = fmul float %IV.S.1, 1.562500e-02
  %103 = fadd float %102, 2.000000e+00
  %104 = fpround float %103 to float
  br label %b42

b38:
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string246, ptr nonnull %33)
  call cc 1000 addrspace(1) void @llrm.qb.B$SASS(ptr @$string247, ptr nonnull %32)
  call cc 1000 addrspace(1) void @llrm.qb.B$OPEN(ptr nonnull %33, i16 1, i16 -1, i16 32)
  call void @llrm.ia16.out.i8(i16 968, i8 -128) memory(inaccessiblemem: readwrite)
  %105 = addrspacecast ptr %32 to ptr addrspace(1)
  br label %b50

b42:
  %106 = phi i16 [ %115, %b46 ], [ -642, %99 ]
  %IV.S. = phi float [ -1.600000e+02, %99 ], [ %IV.S.next., %b46 ]
  %107 = phi i16 [ -160, %99 ], [ %114, %b46 ]
  %108 = fcmp une float %104, 0.000000e+00
  br i1 %108, label %b44, label %b46

b43:
  %IV.S.next.1 = fadd float %IV.S.1, 1.000000e+00
  %109 = add nsw i16 %101, 1
  %110 = getelementptr i8, ptr addrspace(1) %100, i16 642
  %exitcond5 = icmp eq i16 %109, 49
  br i1 %exitcond5, label %b38, label %99

b44:
  %111 = fdiv float %IV.S., %104
  %112 = call i16 @llvm.lrint.i16.f32(float %111)
  br label %b46

b46:
  %sink = phi i16 [ %112, %b44 ], [ %107, %b42 ]
  %113 = getelementptr i8, ptr addrspace(1) %100, i16 %106
  store i16 %sink, ptr addrspace(1) %113, !tbaa !78
  %IV.S.next. = fadd float %IV.S., 1.000000e+00
  %114 = add nsw i16 %107, 1
  %115 = add nsw i16 %106, 2
  %exitcond4 = icmp eq i16 %115, 0
  br i1 %exitcond4, label %b43, label %b42

b50:
  %116 = phi i16 [ %118, %b50 ], [ 384, %b38 ]
  call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %105, i16 0)
  %117 = getelementptr inbounds i8, ptr %32, i16 2
  %data1 = load ptr, ptr %117
  %byte1 = load i8, ptr %data1
  call void @llrm.ia16.out.i8(i16 969, i8 %byte1) memory(inaccessiblemem: readwrite)
  %118 = add nsw i16 %116, -1
  %exitcond6 = icmp eq i16 %118, 0
  br i1 %exitcond6, label %119, label %b50

119:
  br label %120

120:
  %121 = phi i16 [ %129, %b61 ], [ 0, %119 ]
  %122 = phi i16 [ %131, %b61 ], [ 1, %119 ]
  %123 = add i16 %121, 99
  br label %b60

b56:
  call cc 1000 addrspace(1) void @llrm.qb.B$CLOS(i16 1, i16 1)
  store i16 0, ptr %31, !tbaa !2
  store i16 31, ptr %30, !tbaa !2
  store i16 0, ptr %29, !tbaa !2
  store i16 0, ptr %28, !tbaa !2
  store i16 0, ptr %27, !tbaa !2
  store i16 0, ptr %26, !tbaa !2
  store i16 31, ptr %25, !tbaa !2
  store i16 63, ptr %24, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %31, ptr %30, ptr %29, ptr %28, ptr %27, ptr %26, ptr %25, ptr %24)
  store i16 32, ptr %23, !tbaa !2
  store i16 63, ptr %22, !tbaa !2
  store i16 0, ptr %21, !tbaa !2
  store i16 31, ptr %20, !tbaa !2
  store i16 63, ptr %19, !tbaa !2
  store i16 31, ptr %18, !tbaa !2
  store i16 0, ptr %17, !tbaa !2
  store i16 63, ptr %16, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %23, ptr %22, ptr %21, ptr %20, ptr %19, ptr %18, ptr %17, ptr %16)
  store i16 64, ptr %15, !tbaa !2
  store i16 95, ptr %14, !tbaa !2
  store i16 31, ptr %13, !tbaa !2
  store i16 0, ptr %12, !tbaa !2
  store i16 63, ptr %11, !tbaa !2
  store i16 0, ptr %10, !tbaa !2
  store i16 63, ptr %9, !tbaa !2
  store i16 0, ptr %8, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %15, ptr %14, ptr %13, ptr %12, ptr %11, ptr %10, ptr %9, ptr %8)
  store i16 96, ptr %7, !tbaa !2
  store i16 127, ptr %6, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  store i16 63, ptr %4, !tbaa !2
  store i16 0, ptr %3, !tbaa !2
  store i16 0, ptr %2, !tbaa !2
  store i16 0, ptr %1, !tbaa !2
  store i16 0, ptr %0, !tbaa !2
  call cc 1000 addrspace(1) void @SETPAL(ptr %7, ptr %6, ptr %5, ptr %4, ptr %3, ptr %2, ptr %1, ptr %0)
  %124 = load i16, ptr @"XIT%", !tbaa !2
  br label %b65

b60:
  %125 = phi i16 [ %121, %120 ], [ %129, %b60 ]
  call cc 1000 addrspace(1) void @llrm.qb.B$GET3(i16 1, ptr addrspace(1) %105, i16 0)
  %126 = getelementptr inbounds i8, ptr %32, i16 2
  %data = load ptr, ptr %126
  %byte = load i8, ptr %data
  %127 = zext i8 %byte to i16
  %128 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %125
  store i16 %127, ptr %128, !tbaa !4
  %129 = add i16 %125, 1
  %130 = icmp eq i16 %125, %123
  br i1 %130, label %b61, label %b60

b61:
  %131 = add nuw nsw i16 %122, 1
  %exitcond8 = icmp eq i16 %131, 101
  br i1 %exitcond8, label %b56, label %120

b62:
  %132 = add i16 %137, 8
  %exitcond9 = icmp eq i16 %132, 315
  br i1 %exitcond9, label %133, label %b65

133:
  br label %b77

b65:
  %134 = phi i16 [ 15, %b56 ], [ %132, %b62 ]
  %135 = icmp eq i16 %124, 0
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 14, i16 6)
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 %134, i16 7)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 27, i16 -1, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 13, i16 5)
  %136 = add i16 %134, 1
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 %136, i16 8)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 31, i16 -1, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 12, i16 4)
  %137 = add i16 %136, 1
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 %137, i16 9)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 27, i16 -1, i16 1)
  br i1 %135, label %b67, label %b69

b67:
  %138 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %139 = icmp eq i8 %138, 1
  br i1 %139, label %35, label %b62

b69:
  %140 = icmp eq i16 %124, 1
  br i1 %140, label %b2, label %b62

b74:
  %141 = add nuw nsw i16 %145, 10
  %142 = add i16 %150, 8
  %exitcond10 = icmp eq i16 %142, 197
  br i1 %exitcond10, label %143, label %b77

143:
  %144 = getelementptr i8, ptr @"FSIN4%", i16 622
  br label %b90

b77:
  %145 = phi i16 [ 6, %133 ], [ %141, %b74 ]
  %146 = add i16 %145, 1
  %147 = icmp samesign ugt i16 %146, 7
  br i1 %147, label %b79, label %b81

b79:
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 15, i16 %145)
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 304, i16 %145)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 0, i16 -1, i16 1)
  br label %b81

b81:
  %148 = icmp eq i16 %124, 0
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 14, i16 6)
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 305, i16 %146)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 27, i16 -1, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 13, i16 5)
  %149 = add i16 %146, 1
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 306, i16 %149)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 31, i16 -1, i16 1)
  call cc 1000 addrspace(1) void @llrm.qb.B$N1I2(i16 12, i16 4)
  %150 = add i16 %149, 1
  call cc 1000 addrspace(1) void @llrm.qb.B$N2I2(i16 307, i16 %150)
  call cc 1000 addrspace(1) void @llrm.qb.B$LINE(i16 27, i16 -1, i16 1)
  br i1 %148, label %b82, label %b74

b82:
  %151 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %152 = icmp eq i8 %151, 1
  br i1 %152, label %35, label %b74

b90:
  %153 = phi i16 [ 0, %143 ], [ %158, %b136 ], [ %158, %b122 ]
  %154 = phi i16 [ 0, %143 ], [ %168, %b136 ], [ %168, %b122 ]
  %155 = phi i16 [ 0, %143 ], [ %spec.store.select, %b136 ], [ %spec.store.select, %b122 ]
  %156 = phi i16 [ 0, %143 ], [ %spec.store.select2, %b136 ], [ %spec.store.select2, %b122 ]
  %157 = phi i16 [ 0, %143 ], [ %spec.store.select1, %b136 ], [ %spec.store.select1, %b122 ]
  %158 = add i16 %153, 1
  %159 = icmp sgt i16 %158, 140
  %160 = icmp sgt i16 %154, -100
  %161 = and i1 %159, %160
  br i1 %161, label %b92, label %b93

b92:
  %162 = add nsw i16 %154, -1010
  br label %b94

b93:
  %163 = icmp slt i16 %158, 101
  %164 = icmp slt i16 %154, 10000
  %165 = and i1 %163, %164
  %166 = add i16 %154, 1000
  %167 = select i1 %165, i16 %166, i16 %154
  br label %b94

b94:
  %168 = phi i16 [ %162, %b92 ], [ %167, %b93 ]
  %169 = icmp eq i16 %168, -100
  br i1 %169, label %b2, label %b100

b100:
  %170 = add i16 %155, 1
  %171 = icmp eq i16 %170, 220
  %spec.store.select = select i1 %171, i16 0, i16 %170
  %172 = add i16 %157, 1
  %173 = icmp eq i16 %172, 283
  %spec.store.select1 = select i1 %173, i16 0, i16 %172
  %174 = add i16 %156, 1
  %175 = icmp eq i16 %174, 101
  %spec.store.select2 = select i1 %175, i16 0, i16 %174
  %176 = sitofp i16 %spec.store.select to float
  %177 = fdiv float %176, 3.500000e+01
  %178 = call float @llvm.fabs.f32(float %177)
  %179 = fcmp ogt float %178, 0x41E0000000000000
  br i1 %179, label %b114, label %b115, !prof !83

b114:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b115:
  %180 = sitofp i16 %spec.store.select1 to float
  %181 = fdiv float %180, 4.500000e+01
  %182 = call float @llvm.fabs.f32(float %181)
  %183 = fcmp ogt float %182, 0x41E0000000000000
  br i1 %183, label %b116, label %b117, !prof !83

b116:
  call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5) cold
  unreachable

b117:
  %184 = call float @llvm.sin.f32(float %177)
  %185 = fmul float %184, 4.800000e+01
  %186 = call i16 @llvm.lrint.i16.f32(float %185)
  %187 = call float @llvm.sin.f32(float %181)
  %188 = fmul float %187, 6.400000e+01
  %189 = call i16 @llvm.lrint.i16.f32(float %188)
  %invariant.gep4 = getelementptr [2 x i8], ptr @"FSIN4%", i16 %spec.store.select1
  %invariant.gep1 = getelementptr [2 x i8], ptr @"DT100%", i16 %189
  %invariant.gep2 = getelementptr [2 x i8], ptr @"DT%", i16 %186
  %190 = shl i16 %spec.store.select2, 1
  %191 = shl i16 %spec.store.select, 1
  br label %b121

b121:
  %192 = phi ptr [ %242, %b127 ], [ %144, %b117 ]
  %193 = phi i16 [ 8, %b117 ], [ %241, %b127 ]
  %194 = phi i16 [ 160, %b117 ], [ %240, %b127 ]
  %195 = add nuw nsw i16 %194, -24576
  store i16 %195, ptr @b$seg, !tbaa !2
  %gep4 = getelementptr [2 x i8], ptr %invariant.gep4, i16 %193
  %196 = getelementptr i8, ptr %gep4, i16 638
  %197 = load i16, ptr %196, !tbaa !4
  %198 = getelementptr inbounds nuw [2 x i8], ptr @"FSIN1%", i16 %193
  %199 = getelementptr inbounds nuw i8, ptr %198, i16 96
  %200 = load i16, ptr %199, !tbaa !4
  %201 = getelementptr [2 x i8], ptr @"FSIN1%", i16 %200
  %202 = getelementptr [2 x i8], ptr %201, i16 %197
  %203 = getelementptr i8, ptr %202, i16 96
  %204 = load i16, ptr %203, !tbaa !4
  %205 = add nuw i16 %193, 32668
  %206 = mul i16 %204, 642
  %207 = mul i16 %197, 642
  br label %b126

b122:
  %208 = load i16, ptr @"XIT%", !tbaa !2
  switch i16 %208, label %b90 [
    i16 0, label %b134
    i16 1, label %b2
  ]

b126:
  %209 = phi ptr [ %254, %b130 ], [ %192, %b121 ]
  %210 = phi i16 [ %253, %b130 ], [ 0, %b121 ]
  %211 = shl nuw nsw i16 %210, 1
  %212 = getelementptr i8, ptr @"FSIN1%", i16 %191
  %213 = getelementptr i8, ptr %212, i16 %211
  %214 = getelementptr i8, ptr %213, i16 128
  %215 = load i16, ptr %214, !tbaa !4
  %216 = load i16, ptr %209, !tbaa !4
  %217 = add i16 %216, %215
  %218 = mul i16 %217, 321
  %219 = add i16 %205, %218
  %220 = shl i16 %219, 1
  %221 = getelementptr inbounds i8, ptr %34, i16 2
  %222 = load i16, ptr %221, !tbaa !2
  %223 = inttoptr i16 %222 to ptr addrspace(2), !llrm.descriptor !105
  %224 = addrspacecast ptr addrspace(2) %223 to ptr addrspace(1)
  %225 = getelementptr i8, ptr addrspace(1) %224, i16 %220
  %226 = getelementptr i8, ptr addrspace(1) %225, i16 31136
  %227 = load i16, ptr addrspace(1) %226, !tbaa !78
  %gep1 = getelementptr [2 x i8], ptr %invariant.gep1, i16 %227
  %228 = getelementptr i8, ptr %gep1, i16 360
  %229 = load i16, ptr %228, !tbaa !4
  %230 = add i16 %206, %207
  %231 = getelementptr i8, ptr addrspace(1) %224, i16 30848
  %232 = getelementptr i8, ptr addrspace(1) %231, i16 %230
  %233 = shl nuw nsw i16 %210, 1
  %234 = getelementptr i8, ptr addrspace(1) %232, i16 %233
  %235 = load i16, ptr addrspace(1) %234, !tbaa !78
  %gep2 = getelementptr [2 x i8], ptr %invariant.gep2, i16 %235
  %236 = getelementptr i8, ptr %gep2, i16 384
  %237 = load i16, ptr %236, !tbaa !4
  %238 = add i16 %237, %229
  %239 = icmp sgt i16 %238, %168
  br i1 %239, label %b130, label %b129

b127:
  %240 = add nuw nsw i16 %194, 20
  %241 = add nuw nsw i16 %193, 1
  %242 = getelementptr i8, ptr %192, i16 2
  %exitcond12 = icmp eq i16 %241, 192
  br i1 %exitcond12, label %b122, label %b121

b129:
  %243 = getelementptr inbounds [2 x i8], ptr @"SP%", i16 %238
  %244 = load i16, ptr %243, !tbaa !4
  %245 = icmp eq i16 %244, 129
  br i1 %245, label %b131, label %b130

b130:
  %246 = phi i16 [ %272, %b131 ], [ 0, %b126 ], [ %244, %b129 ]
  %247 = trunc i16 %246 to i8
  %248 = load i16, ptr @b$seg, !tbaa !2
  %249 = inttoptr i16 %248 to ptr addrspace(2)
  %250 = addrspacecast ptr addrspace(2) %249 to ptr addrspace(1)
  %251 = getelementptr i8, ptr addrspace(1) %250, i16 16
  %252 = getelementptr i8, ptr addrspace(1) %251, i16 %210
  store volatile i8 %247, ptr addrspace(1) %252
  %253 = add nuw nsw i16 %210, 1
  %254 = getelementptr i8, ptr %209, i16 -2
  %exitcond11 = icmp eq i16 %253, 288
  br i1 %exitcond11, label %b127, label %b126

b131:
  %255 = shl nuw nsw i16 %210, 1
  %256 = getelementptr i8, ptr @"FSIN3%", i16 %255
  %257 = getelementptr i8, ptr %256, i16 1312
  %258 = load i16, ptr %257, !tbaa !4
  %259 = shl nuw nsw i16 %210, 1
  %260 = getelementptr i8, ptr @"FSIN2%", i16 %190
  %261 = getelementptr i8, ptr %260, i16 %259
  %262 = getelementptr i8, ptr %261, i16 1312
  %263 = load i16, ptr %262, !tbaa !4
  %264 = mul i16 %193, 2
  %265 = getelementptr inbounds i8, ptr @"FSIN2%", i16 %264
  %266 = getelementptr inbounds i8, ptr %265, i16 1280
  %267 = load i16, ptr %266, !tbaa !4
  %268 = getelementptr [2 x i8], ptr @"MOD256128%", i16 %258
  %269 = getelementptr [2 x i8], ptr %268, i16 %263
  %270 = getelementptr [2 x i8], ptr %269, i16 %267
  %271 = getelementptr i8, ptr %270, i16 336
  %272 = load i16, ptr %271, !tbaa !4
  br label %b130

b134:
  %273 = call i8 @llrm.ia16.in.i8(i16 96) memory(inaccessiblemem: readwrite)
  %274 = icmp eq i8 %273, 1
  br i1 %274, label %35, label %b136

b136:
  %275 = icmp eq i16 %208, 1
  br i1 %275, label %b2, label %b90
}

define cc 1000 void @BENCHMARK(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %1 = alloca i32
  %2 = alloca i32
  %3 = alloca [36 x i8]
  %4 = getelementptr inbounds nuw i8, ptr %3, i16 18
  call void @llvm.memset.p0.i16(ptr align 2 %3, i8 0, i16 36, i1 false)
  store i32 0, ptr %1, !tbaa !2
  store i32 0, ptr %2, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 767, i16 2, i16 257, ptr nonnull %3)
  call cc 1000 addrspace(1) void @llrm.qb.B$DDIM(i16 0, i16 5, i16 4, i16 257, ptr nonnull %4)
  call cc 1000 addrspace(1) void @TSCSNAP(ptr nonnull %1, ptr nonnull %2)
  store i16 -24576, ptr @b$seg, !tbaa !2
  br label %b5

b5:
  %5 = phi ptr addrspace(1) [ %16, %b5 ], [ addrspacecast (ptr addrspace(2) inttoptr (i16 -24576 to ptr addrspace(2)) to ptr addrspace(1)), %b1 ]
  %6 = phi i32 [ %15, %b5 ], [ 64000, %b1 ]
  %7 = phi i32 [ 1, %b1 ], [ %12, %b5 ]
  %8 = phi i32 [ 0, %b1 ], [ %14, %b5 ]
  %9 = load volatile i8, ptr addrspace(1) %5
  %10 = zext i8 %9 to i32
  %11 = add nsw i32 %7, %10
  %12 = srem i32 %11, 65521
  %13 = add nsw i32 %12, %8
  %14 = srem i32 %13, 65521
  %15 = add nsw i32 %6, -1
  %16 = getelementptr i8, ptr addrspace(1) %5, i16 1
  %exitcond = icmp eq i32 %15, 0
  br i1 %exitcond, label %b6, label %b5

b6:
  %17 = load i16, ptr %0
  %18 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %17)
  %19 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %18)
  %20 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string248, ptr %19)
  %21 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %20, ptr @$string249)
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %21, i16 0, i16 -1536)
  call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  call void @llrm.ia16.out.i8(i16 967, i8 0) memory(inaccessiblemem: readwrite)
  %22 = getelementptr inbounds i8, ptr %3, i16 2
  %23 = load i16, ptr %22, !tbaa !2
  %24 = inttoptr i16 %23 to ptr addrspace(2), !llrm.descriptor !106
  br label %b10

b10:
  %25 = phi i16 [ %31, %b10 ], [ -1536, %b6 ]
  %26 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %27 = getelementptr i8, ptr addrspace(1) %26, i16 %25
  %28 = getelementptr i8, ptr addrspace(1) %27, i16 1536
  %29 = call i8 @llrm.ia16.in.i8(i16 969) memory(inaccessiblemem: readwrite)
  %30 = zext i8 %29 to i16
  store i16 %30, ptr addrspace(1) %28, !tbaa !80
  %31 = add nsw i16 %25, 2
  %exitcond1 = icmp eq i16 %31, 0
  br i1 %exitcond1, label %b11, label %b10

b11:
  %32 = addrspacecast ptr addrspace(2) %24 to ptr addrspace(1)
  %33 = getelementptr inbounds nuw i8, ptr %3, i16 20
  %34 = addrspacecast ptr addrspace(1) %32 to ptr addrspace(2)
  %35 = ptrtoint ptr addrspace(2) %34 to i16
  store i16 %35, ptr @b$seg, !tbaa !2
  %36 = load i16, ptr %0
  %37 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %36)
  %38 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %37)
  %39 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string250, ptr %38)
  %40 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %39, ptr @$string251)
  %41 = getelementptr inbounds i8, ptr %3, i16 2
  %42 = load i16, ptr %41, !tbaa !2
  %43 = inttoptr i16 %42 to ptr addrspace(2), !llrm.descriptor !106
  %44 = addrspacecast ptr addrspace(2) %43 to ptr addrspace(1)
  %45 = ptrtoint ptr addrspace(1) %44 to i32
  %46 = trunc i32 %45 to i16
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %40, i16 %46, i16 1536)
  %47 = load i16, ptr %33, !tbaa !2
  %48 = inttoptr i16 %47 to ptr addrspace(2), !llrm.descriptor !106
  %49 = addrspacecast ptr addrspace(2) %48 to ptr addrspace(1)
  %50 = load i32, ptr @"BENCHHI&", align 4, !tbaa !2
  store i32 %50, ptr addrspace(1) %49, !tbaa !82
  %51 = getelementptr i8, ptr addrspace(1) %49, i16 4
  %52 = load i32, ptr @"BENCHLO&", align 4, !tbaa !2
  store i32 %52, ptr addrspace(1) %51, !tbaa !82
  %53 = getelementptr i8, ptr addrspace(1) %49, i16 8
  %54 = load i32, ptr %1, !tbaa !2
  store i32 %54, ptr addrspace(1) %53, !tbaa !82
  %55 = getelementptr i8, ptr addrspace(1) %49, i16 12
  %56 = load i32, ptr %2, !tbaa !2
  store i32 %56, ptr addrspace(1) %55, !tbaa !82
  %57 = getelementptr i8, ptr addrspace(1) %49, i16 16
  store i32 %14, ptr addrspace(1) %57, !tbaa !82
  %58 = getelementptr i8, ptr addrspace(1) %49, i16 20
  store i32 %12, ptr addrspace(1) %58, !tbaa !82
  %59 = addrspacecast ptr addrspace(1) %49 to ptr addrspace(2)
  %60 = ptrtoint ptr addrspace(2) %59 to i16
  store i16 %60, ptr @b$seg, !tbaa !2
  %61 = load i16, ptr %0
  %62 = call cc 1000 addrspace(1) ptr @llrm.qb.B$STI2(i16 %61)
  %63 = call cc 1000 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %62)
  %64 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string252, ptr %63)
  %65 = call cc 1000 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %64, ptr @$string253)
  %66 = load i16, ptr %33, !tbaa !2
  %67 = inttoptr i16 %66 to ptr addrspace(2), !llrm.descriptor !106
  %68 = addrspacecast ptr addrspace(2) %67 to ptr addrspace(1)
  %69 = ptrtoint ptr addrspace(1) %68 to i32
  %70 = trunc i32 %69 to i16
  call cc 1000 addrspace(1) void @llrm.qb.B$BSAV(ptr %65, i16 %70, i16 24)
  call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  call cc 1000 addrspace(1) void @TSCSNAP(ptr @"BENCHHI&", ptr @"BENCHLO&")
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %4)
  call cc 1000 addrspace(1) void @llrm.qb.B$ERAS(ptr nonnull %3)
  ret void
}

declare cc 1000 void @llrm.qb.$QB$ZBSS() addrspace(1) nocallback nounwind

declare cc 1000 void @llrm.qb.B$RNZP(double) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$FCMD() addrspace(1) nocallback

declare cc 1000 i16 @llrm.qb.B$SCMP(ptr, ptr) addrspace(1) threeway nocallback nounwind flagsresult

declare cc 1000 void @llrm.qb.B$N1I2(i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$N2I2(i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$LINE(i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$SCLS(i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DDIM(i16, i16, i16, i16, ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare cc 1000 void @llrm.qb.B$CSCN(i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$OPEN(ptr, i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$GET3(i16, ptr addrspace(1), i16) addrspace(1) nocallback

declare cc 1000 i16 @llrm.qb.B$FASC(ptr releases) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1000 void @llrm.qb.B$CLOS(i16, i16) addrspace(1) nocallback

declare float @llvm.fabs.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) nocallback noreturn

declare float @llvm.sin.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.lrint.i16.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$ERAS(ptr nocapture noretain) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$STDL(ptr) addrspace(1) nocallback nounwind

declare cc 1000 ptr @llrm.qb.B$INKY() addrspace(1) nocallback

declare float @llvm.cos.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare cc 1000 void @llrm.qb.B$COLR(i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$LOCT(i16, i16, i16, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare void @llrm.ia16.out.i8(i16, i8) nocallback nofree nounwind willreturn memory(readwrite)

declare cc 1000 ptr @llrm.qb.B$RND0() addrspace(1) nocallback

declare float @llvm.rint.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.sqrt.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.log2.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.lrint.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.exp2.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PAIN(i16, i16) addrspace(1) nocallback

declare cc 1000 i16 @llrm.qb.B$PNI2(i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$PSTC(i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$GET4(i16, i32, ptr addrspace(1), i16) addrspace(1) nocallback

declare i8 @llrm.ia16.in.i8(i16) nocallback nofree nounwind willreturn memory(readwrite)

declare cc 1000 ptr @llrm.qb.B$FMID(ptr releases, i16, i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1000 ptr @llrm.qb.B$FCHR(i16) addrspace(1) alwaysinline "llrm-fp-eval"="x87-extended" nocallback

declare cc 1000 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$CIRC(float, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$PUT3(i16, ptr addrspace(1), i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$N1R4(float, float) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$N2R4(float, float) addrspace(1) nocallback

declare cc 1000 void @TSCSNAP(ptr, ptr) addrspace(1)

declare cc 1000 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1000 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$BSAV(ptr, i16, i16) addrspace(1) nocallback

declare cc 1000 void @llrm.qb.B$DSG0() addrspace(1) nocallback nounwind

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.smin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare float @llvm.ldexp.f32.i16(float, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.memset.p1.i16(ptr addrspace(1) nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare i32 @llvm.smin.i32(i32, i32) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare { i16, i1 } @llvm.usub.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{!"allocation.0", !3, i64 0}
!10 = !{!9, !9, i64 0}
!11 = !{!"allocation.1", !3, i64 0}
!12 = !{!11, !11, i64 0}
!13 = !{!"allocation.2", !3, i64 0}
!14 = !{!13, !13, i64 0}
!15 = !{!"allocation.3", !3, i64 0}
!16 = !{!15, !15, i64 0}
!17 = !{!"allocation.4", !3, i64 0}
!18 = !{!17, !17, i64 0}
!19 = !{!"allocation.5", !3, i64 0}
!20 = !{!19, !19, i64 0}
!21 = !{!"allocation.6", !3, i64 0}
!22 = !{!21, !21, i64 0}
!23 = !{!"allocation.7", !3, i64 0}
!24 = !{!23, !23, i64 0}
!25 = !{!"allocation.8", !3, i64 0}
!26 = !{!25, !25, i64 0}
!27 = !{!"allocation.9", !3, i64 0}
!28 = !{!27, !27, i64 0}
!29 = !{!"allocation.10", !3, i64 0}
!30 = !{!29, !29, i64 0}
!31 = !{!"allocation.11", !3, i64 0}
!32 = !{!31, !31, i64 0}
!33 = !{!"allocation.12", !3, i64 0}
!34 = !{!33, !33, i64 0}
!35 = !{!"allocation.13", !3, i64 0}
!36 = !{!35, !35, i64 0}
!37 = !{!"allocation.14", !3, i64 0}
!38 = !{!37, !37, i64 0}
!39 = !{!"allocation.15", !3, i64 0}
!40 = !{!39, !39, i64 0}
!41 = !{!"allocation.16", !3, i64 0}
!42 = !{!41, !41, i64 0}
!43 = !{!"allocation.17", !3, i64 0}
!44 = !{!43, !43, i64 0}
!45 = !{!"allocation.18", !3, i64 0}
!46 = !{!45, !45, i64 0}
!47 = !{!"allocation.19", !3, i64 0}
!48 = !{!47, !47, i64 0}
!49 = !{!"allocation.20", !3, i64 0}
!50 = !{!49, !49, i64 0}
!51 = !{!"allocation.21", !3, i64 0}
!52 = !{!51, !51, i64 0}
!53 = !{!"allocation.22", !3, i64 0}
!54 = !{!53, !53, i64 0}
!55 = !{!"allocation.23", !3, i64 0}
!56 = !{!55, !55, i64 0}
!57 = !{!"allocation.24", !3, i64 0}
!58 = !{!57, !57, i64 0}
!59 = !{!"allocation.25", !3, i64 0}
!60 = !{!59, !59, i64 0}
!61 = !{!"allocation.26", !3, i64 0}
!62 = !{!61, !61, i64 0}
!63 = !{!"allocation.27", !3, i64 0}
!64 = !{!63, !63, i64 0}
!65 = !{!"allocation.28", !3, i64 0}
!66 = !{!65, !65, i64 0}
!67 = !{!"allocation.29", !3, i64 0}
!68 = !{!67, !67, i64 0}
!69 = !{!"allocation.30", !3, i64 0}
!70 = !{!69, !69, i64 0}
!71 = !{!"allocation.31", !3, i64 0}
!72 = !{!71, !71, i64 0}
!73 = !{!"allocation.32", !3, i64 0}
!74 = !{!73, !73, i64 0}
!75 = !{!"allocation.33", !3, i64 0}
!76 = !{!75, !75, i64 0}
!77 = !{!"allocation.34", !3, i64 0}
!78 = !{!77, !77, i64 0}
!79 = !{!"allocation.35", !3, i64 0}
!80 = !{!79, !79, i64 0}
!81 = !{!"allocation.36", !3, i64 0}
!82 = !{!81, !81, i64 0}
!83 = !{!"branch_weights", i32 1, i32 1048575}
!84 = !{!"branch_weights", i32 1048575, i32 1}
!85 = !{}
!86 = !{}
!87 = !{}
!88 = !{}
!89 = !{}
!90 = !{}
!91 = !{}
!92 = !{}
!93 = !{}
!94 = !{}
!95 = !{}
!96 = !{}
!97 = !{}
!98 = !{}
!99 = !{}
!100 = !{}
!101 = !{}
!102 = !{}
!103 = !{}
!104 = !{}
!105 = !{}
!106 = !{}
!107 = !{!"branch_weights", i32 1048575, i32 1}
!108 = !{!"branch_weights", i32 1048575, i32 1}
!109 = !{!"branch_weights", i32 1048575, i32 1}
!110 = !{!"branch_weights", i32 1048575, i32 1}
!111 = !{!"branch_weights", i32 1048575, i32 1}
!112 = !{!"branch_weights", i32 1048575, i32 1}
!113 = !{!"branch_weights", i32 1048575, i32 1}
!114 = !{!"branch_weights", i32 127, i32 134217473}
!115 = !{!"branch_weights", i32 1, i32 127}
