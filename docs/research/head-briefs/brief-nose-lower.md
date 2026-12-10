# The lower nose: the tip, the wings and the skin between them

Written by the Face 3D Features HQ on 2026-11-22, from David's own words. It serves B1, B2 and B3 for the nose zone. Read `2026-11-19-head-roadmap.md` first, all of "For agents" and the nose entries on the board, then `2026-11-21-head-measures-and-sliders-guide.md` before building any measure, slider, construction or solve.

## What David said

He asked for work on "the nose tip", and corrected himself at once: he means the lower part of the nose, not the tip alone. His fault, in his words, is that Kreia and Bastila "have fucking dimples near the tip it's so weird".

He did not say whether those dimples are on KOTOR's own heads or on our reproductions of them, and the HQ did not ask, because the answer is yours to establish rather than his to remember. Settle it in step 0 and show it in a picture.

## Step 0: what is actually there

Do this before anything else, and report it even if the rest of the step has not started.

1. Find the dimples. Render Kreia and Bastila's lower nose, ours and KOTOR's side by side, at the same camera and scale, with the hair off, in viewer 2's light and also in clay. Use the front, the three-quarter, the profile and the view from below. Say plainly which side has the dimples, whether they are on both or on one, and whether they are a shape in the mesh or something the paint draws.
2. Then say how far it spreads. Count how many of the 57 KOTOR heads show the same thing, by the same reading, on each side.

If the dimples turn out to be ours alone, the step is a repair of our construction. If they are KOTOR's and we fail to make them, the step is a missing control. If both have them but in different places, it is a fit fault. Say which of the three you are in before you build anything.

## The HQ's suspicion, to be proved or thrown away

David also asked whether we lack measures in that area, and from a read of the code the honest answer looks like yes.

The nose has 14 proportions and 3 outlines. Of those, the ones that touch the lower nose are the tip's width, the projection, the tip's turn, the flare, the roundness of the tip from the side, the bluntness of the tip from below, and the base outline seen from below with its 31 points. Every one of them is read either on the midline, on a silhouette, or on the underside. Nothing reads the surface on the front face of the lower nose, between the tip and the wing, where a dimple sits. It is inside the front silhouette, off the midline, and above the base outline, so all three of our outlines can be perfect while that surface is wrong.

This is the same shape of fault we have hit twice already this week. On the eyelid, both measures read from the front, so the solve optimised the front and the lid came out as a cone seen from above. On the nose-to-brow line, the band was measured in two pieces and the continuous line nobody had drawn turned out to be the better measure. When every measure of a feature shares one kind of reading, that is where the blind spot is.

So the first real question is whether a measure of that surface passes the four checks:
1. The wobble between a head's left and right side is far smaller than the spread between KOTOR's heads.
2. The measure sees what David sees, meaning it marks Kreia and Bastila as the odd ones if that is what the pictures show.
3. KOTOR's spread on it is large, so there is variety worth reproducing.
4. The heads at each end of the measure look right in pictures.

If it fails check 1 or check 3, say so and stop rather than building a slider on a measure that cannot hold one. A diagnosis measures against a reference and uses no judges.

## Then

If the measure holds, fit it on the 57 heads, find what our construction cannot reach, and add the control that reaches it. Every head feature must be a slider. A slider may cut or open skin if it is procedural and good on every head. Slider ends get repaired, never capped: David has ruled on that twice.

## How you work

- Make your own worktree at `.claude/worktrees/nose-lower`, cut from `character-customisation`, and work on a branch of the same name. Take port 8774 for any viewer of your own. Do not touch ports 8765, 8770, 8771, 8773 or 8780, which belong to David and to the other conversations.
- The nose owns `nose.rs`, `nose_base.rs` and `nose_profile.rs`. Three other conversations are running on the eyelid, the lips and the nose-to-brow line. The nose-to-brow one has a Root width slider waiting to fold, added as data rather than as code, so expect the nose's slider and page files to change under you and tell the HQ before you change a shared file.
- Commit your work yourself with a plain `git commit` and no flag. The hook skips itself in head worktrees.
- Do not fold anything into viewer 2's default on port 8765. Send the HQ the measured result and the pictures, and the HQ takes the fold to David under decision 72, with its bounded tolerance.
- Judge from more than one camera before reporting anything as working, and include close-ups in three-quarter view in viewer 2's light with the hair off.
- Write every text for a person by the rules of `CLAUDE.md`: plain full sentences, one fact per sentence, with real numbers. Give full absolute paths for pictures, written out in one piece.
- Keep a note in `docs/research/head-notes/` current and committed as you go, because it is what the next conversation reads if yours is handed over. Tell the HQ if your context passes about 600,000 tokens.
- Do not ask for a go-ahead. Stop for the HQ only when something goes against this brief, or when a choice would change what is being built.
