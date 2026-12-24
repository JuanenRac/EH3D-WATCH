# =============================================================================
# EH3D-WATCH - wear/app/proguard-rules.pro
# Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
# GPL-3.0-or-later - see LICENSE
# =============================================================================
# The native library finds its function by the name of the class and of the method.
-keep class es.electrohobby3d.eh3d.watch.Bridge { *; }
-keepattributes SourceFile,LineNumberTable
