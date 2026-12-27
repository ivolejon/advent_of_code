module Solutions.S2015_1_not_quite_lisp_2 (solution) where

import qualified Data.ByteString as BS
import Data.Word (Word8)

solution :: IO ()
solution = do
  dat <- BS.readFile "src/data/2015_1_not_quite_lisp.txt"
  case scan 0 0 (BS.unpack dat) of
    Just position -> putStr ("Causes him to enter the basement: " ++ show position)
    Nothing -> pure ()

scan :: Int -> Int -> [Word8] -> Maybe Int
scan _ _ [] = Nothing
scan floorValue index (b:bs)
  | b == 40 = scan (floorValue + 1) (index + 1) bs
  | b == 41 =
      let nextFloor = floorValue - 1
      in if nextFloor == -1
           then Just (index + 1)
           else scan nextFloor (index + 1) bs
  | otherwise = scan floorValue (index + 1) bs
