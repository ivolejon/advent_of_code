module Solutions.S2026_2_fulminating_farmland_2 (solution) where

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

updateAt :: Int -> Int -> [Int] -> [Int]
updateAt index delta counts =
    [ if i == index then value + delta else value
    | (i, value) <- zip [0 ..] counts
    ]

solution :: IO ()
solution = do
    contents <- readFile "src/data/2026_2_fulminating_farmland.txt"
    let colors = map colorIndex (filter (not . isWhitespace) contents)
        initialCounts = foldl' (\acc idx -> updateAt idx 1 acc) (replicate 6 0) colors
        total = simulate 0 initialCounts (length colors) 0
    putStrLn ("Part 2 total distance: " ++ show total)
  where
    isWhitespace c = c `elem` " \t\r\n\v\f"

simulate :: Int -> [Int] -> Int -> Int -> Int
simulate _ _ 0 total = total
simulate pos counts remaining total =
    case pickStep 6 of
        Nothing -> total
        Just (step, target) ->
            let nextCounts = updateAt target (-1) counts
                nextPos = target
            in simulate nextPos nextCounts (remaining - 1) (total + step)
  where
    pickStep :: Int -> Maybe (Int, Int)
    pickStep step
        | step < 1 = Nothing
        | (counts !! target) > 0 = Just (step, target)
        | otherwise = pickStep (step - 1)
      where
        target = (pos + step) `mod` 6
