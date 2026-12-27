module Solutions.S2026_2_fulminating_farmland_1 (solution) where

import Data.List (foldl')

colorIndex :: Char -> Int
colorIndex c =
    case c of
        'r' -> 0
        'o' -> 1
        'y' -> 2
        'g' -> 3
        'b' -> 4
        'v' -> 5
        _ -> error "InvalidColor"

solution :: IO ()
solution = do
    contents <- readFile "src/data/2026_2_fulminating_farmland.txt"
    let colors = map colorIndex (filter (not . isWhitespace) contents)
        (total, _) = foldl' step (0, 0) colors
    putStrLn ("Total distance: " ++ show total)
  where
    step (total, pos) target =
        let distance = if target > pos then target - pos else target + 6 - pos
        in (total + distance, target)
    isWhitespace c = c `elem` " \t\r\n\v\f"
