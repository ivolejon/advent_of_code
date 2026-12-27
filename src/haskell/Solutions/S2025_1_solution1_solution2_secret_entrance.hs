module Solutions.S2025_1_solution1_solution2_secret_entrance (solution) where

data Direction = DirLeft | DirRight | DirUnknown
    deriving (Eq)

filePath :: String
filePath = "src/data/2025_1_solution1_solution2_secret_entrance.txt"

solution :: IO ()
solution = do
    content <- readFile filePath
    let rows = filter (not . null) (lines content)
        (_, hits, passes) = foldl step (50, 0 :: Int, 0 :: Int) rows
    putStrLn ("Slutposition på visaren: " ++ show hits)
    putStrLn ("Antal varv runt visaren: " ++ show passes)
  where
    step (dial, hitCount, passCount) row =
        let direction = getDirection row
            rotateValue = parseInt row
            (newValue, passesForRow) = case direction of
                DirLeft -> dailLeft dial rotateValue
                DirRight -> dailRight dial rotateValue
                DirUnknown -> (dial, 0)
            hitCount' = if newValue == 0 then hitCount + 1 else hitCount
        in (newValue, hitCount', passCount + passesForRow)

getDirection :: String -> Direction
getDirection [] = DirUnknown
getDirection (firstChar : _)
    | firstChar == 'L' = DirLeft
    | firstChar == 'R' = DirRight
    | otherwise = DirUnknown

parseInt :: String -> Int
parseInt row = read (drop 1 row)

dailLeft :: Int -> Int -> (Int, Int)
dailLeft sum value =
    let passes = value `div` 100
        remainder = value `mod` 100
        passes' = if sum > 0 && sum - remainder <= 0 then passes + 1 else passes
    in ((sum - value) `mod` 100, passes')

dailRight :: Int -> Int -> (Int, Int)
dailRight sum value =
    let passes = value `div` 100
        remainder = value `mod` 100
        passes' = if sum + remainder >= 100 then passes + 1 else passes
    in ((sum + value) `mod` 100, passes')
