// One body, in one row: `render::Who` fills it in, and one order sends it.
uniform vec4 uB[11];
uniform vec4 uPen;            // the outline: see below
#define uAt uB[0]             // place, size
#define uHead uB[1]           // head centre at rest; w: size of the head, 0 for a thing, below it for a thing that is a warning and stays lit
#define uMood uB[2]           // eyes shut, mouth open, anger, and mirth (below zero: pain)
#define uGaze uB[3]           // look z, look y, stubble, features (bits)
#define uCast uB[4]           // how wide the eyes open, their slant, weight of brow, width of mouth
#define uTint uB[5]           // hit flash or status: colour, amount
#define uGlow uB[6]           // aura: colour, amount
#define uSide uB[7].x         // -1 for somebody drawn in the glass
#define uFront uB[7].y        // which way the body looks
#define uFade uB[7].z
#define uBulk uB[7].w         // metres of flesh more than was sculpted, below the chin
#define uSmear uB[8].xy       // strength, streak seed
#define uPool uB[8].z         // under this height they are under water
#define uPalRow uB[8].w
#define uDusk uB[9].x
#define uFrieze uB[9].y       // how far they are part of the crowd rather than of the fight
#define uOurs uB[9].z         // one of the heroes, or something they hold
#define uHurt uB[9].w         // what a beating has left: a bit for each of look::MARKS
#define uPose uB[10].xy       // the first of their bones, now and a tick ago
#define uInk uPen.x           // outline width in metres; zero for the body itself
#define uBehind uPen.y        // pushes the outline back, so that only the silhouette keeps it
#define uLine uPen.z          // 1: the light behind them, 2: the ink outside that
#define uHalo uPen.w          // how much paper is left around them
