module Solutions.S2015_3_perfectly_spherical_house_in_a_vacuum_1 (solution) where

import qualified Data.Set as Set

move :: (Int, Int) -> Char -> (Int, Int)
move (x, y) '>' = (x + 1, y)
move (x, y) '<' = (x - 1, y)
move (x, y) '^' = (x, y + 1)
move (x, y) 'v' = (x, y - 1)
move pos _ = pos

solution :: IO ()
solution = do
    input <- readFile "src/data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"
    let positions = scanl move (0, 0) input
        uniqueHouses = Set.size (Set.fromList positions)
    putStrLn ("Number of unique houses that received at least one present: " ++ show uniqueHouses)
