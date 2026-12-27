module Solutions.S2015_3_perfectly_spherical_house_in_a_vacuum_2 (solution) where

import qualified Data.Set as Set

move :: (Int, Int) -> Char -> (Int, Int)
move (x, y) '>' = (x + 1, y)
move (x, y) '<' = (x - 1, y)
move (x, y) '^' = (x, y + 1)
move (x, y) 'v' = (x, y - 1)
move pos _ = pos

paths :: (Int, Int) -> (Int, Int) -> Bool -> String -> ([(Int, Int)], [(Int, Int)])
paths _ _ _ [] = ([], [])
paths santa robo True (c:cs) =
    let santa' = move santa c
        (santaRest, roboRest) = paths santa' robo False cs
    in (santa' : santaRest, roboRest)
paths santa robo False (c:cs) =
    let robo' = move robo c
        (santaRest, roboRest) = paths santa robo' True cs
    in (santaRest, robo' : roboRest)

solution :: IO ()
solution = do
    input <- readFile "src/data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"
    let (santaRest, roboRest) = paths (0, 0) (0, 0) True input
        uniqueHouses = Set.size (Set.fromList ((0, 0) : santaRest ++ roboRest))
    putStrLn ("Antal unika hus som fått minst en present: " ++ show uniqueHouses)
